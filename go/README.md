# sampling, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sampling.svg)](https://pkg.go.dev/ricemath.com/sampling)

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns. People use it for games, simulations, tests and experiments. For example, you can make 1,000 random heights of adults to test a program. The numbers are exact, and the library never fails without telling you.

Package `sampling` is the Go version of the library. It uses only the Go standard library. You give it the random words and the buffers.

### Words to know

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
- **Degrees of freedom:** a number that sets the shape of a chi-squared or t pattern.

## Install

The Go module is not released yet, so `go get` does not work yet. Build it from a checkout of the repository.

Use Go 1.24 or later. The module is `ricemath.com/sampling` and the package is `sampling`. It needs no cgo and no other module. The tests run on Linux (amd64). The code also builds for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and `linux/s390x`.

```sh
git clone https://github.com/ricemath/ricemath-sampling.git
cd ricemath-sampling/go
go build ./...
go test ./...
```

To use the package in your own module, make a workspace. A workspace tells the `go` command where to find a module on your disk:

```sh
cd /path/to/your/module
go work init . /path/to/ricemath-sampling/go
```

Import line: `import sampling "ricemath.com/sampling"`.

## Quick start

This program gets one result. It needs no random source, because `UniformOpen` takes the 64 random bits as an argument.

```go
package main

import (
	"fmt"

	sampling "ricemath.com/sampling"
)

func main() {
	value := sampling.UniformOpen[float64](0)
	fmt.Printf("uniform_open %.10g\n", value)
}
```

```text
uniform_open 1.110223025e-16
```

This program shows an error. It checks the error with `errors.Is` and reads its fields with `errors.As`.

```go
package main

import (
	"errors"
	"fmt"

	sampling "ricemath.com/sampling"
)

func main() {
	// A rate of 0 is not allowed. The call checks the input before it draws, so no source is needed.
	_, err := sampling.Exponential[float64](0, nil)
	fmt.Printf("invalid input: %t\n", errors.Is(err, sampling.ErrInvalidInput))
	var detail *sampling.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument %s: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("%v\n", err)
}
```

```text
invalid input: true
argument rate: must be finite and positive
invalid input rate: must be finite and positive
```

## Functions

Click a name to read its section. The last rows list the other Go functions, which have no section yet.

| Name | Use |
|---|---|
| [`UniformOpen`](#uniformopen), [`UniformFine`](#uniformfine), [`UniformBelow`](#uniformbelow), [`Shuffle`](#shuffle) | Random numbers and shuffling. |
| [`Exponential`](#exponential), [`Weibull`](#weibull), [`Gumbel`](#gumbel), [`Logistic`](#logistic), [`Cauchy`](#cauchy), [`Pareto`](#pareto) | Waiting times, lifetimes and heavy tails. |
| [`StandardNormal`](#standardnormal), [`Normal`](#normal), [`NormalTail`](#normaltail) | Normal (bell curve) numbers. |
| [`Gamma`](#gamma), [`Beta`](#beta), [`ChiSquared`](#chisquared), [`StudentT`](#studentt) | Gamma family. |
| [`Bernoulli`](#bernoulli), [`BernoulliRatio`](#bernoulliratio), [`Geometric`](#geometric) | Yes or no trials and counts. |
| [`AliasBuild`](#aliasbuild), [`AliasSample`](#aliassample), [`ChooseSorted`](#choosesorted), [`ReservoirOffer`](#reservoiroffer), [`WeightedReservoirOffer`](#weightedreservoiroffer) | Weighted choice, subsets and streams. |
| [`Stratified`](#stratified), [`LatinHypercube`](#latinhypercube) | Space-filling sample points. |
| `NormalTruncated`, `NormalBetween`, `CholeskyLower`, `MultivariateNormal`, `UnitSphere`, `UnitBall` | More normal samplers, multivariate normal samples, points on and in the unit sphere. |
| `Dirichlet`, `FisherF` | More gamma-family samplers. |
| `Poisson`, `Binomial`, `Hypergeometric`, `Multinomial` | More discrete samplers. |
| `AliasWeightsFromFloat`, `AliasBuildFloat` | Alias tables from decimal weights. |
| `ReservoirSkipStart`, `ReservoirSkipNext` | Skip-ahead reservoir sampling. |
| `LatinHypercubeCentered`, `LatinHypercubeCentred` (deprecated alias), `JitteredGrid` | More stratified designs. |
| `Float`, `RandomSource`, `Version` | The type set `~float32 \| ~float64`, the interface with `NextU64() uint64`, and the version of the Rust crate. |

Each example below uses this random source. It gives a fixed sequence, so the output repeats. In your programs, use a source of independent uniform 64-bit words.

```go
// source:start
type source struct{ state uint64 }

func (r *source) NextU64() uint64 {
	r.state += 0x9e3779b97f4a7c15
	z := r.state
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb
	return z ^ (z >> 31)
}
// source:end
```

Each example also needs the imports `fmt` and `sampling "ricemath.com/sampling"`.

### `UniformOpen`

- **In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.
- **Call:** `func UniformOpen[T Float](word uint64) T`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bits` | `uint64` | 64 random bits, any value | the random bits to turn into a number. | none |

- **Result:** `T`. A number strictly between 0 and 1. Single precision: call `UniformOpen[float32]`.
- **Errors:** None. The function gives no error.
- **Example:**

```go
fmt.Printf("%.6g\n", sampling.UniformOpen[float64](1<<63))
```

```text
0.5
```

- **Method:** Turns the bits into a fraction with exact spacing.

### `UniformFine`

- **In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.
- **Call:** `func UniformFine[T Float](rng RandomSource) T`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`. A number above 0 and below 1. Very small values occur with the right chance. Single precision: call `UniformFine[float32]`.
- **Errors:** None. The function gives no error.
- **Example:**

```go
rng := &source{state: 1}
fmt.Printf("%.6g\n", sampling.UniformFine[float64](rng))
```

```text
0.872891
```

- **Method:** Draws bits again to add detail, so tiny values keep their true chance.

### `UniformBelow`

- **In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.
- **Call:** `func UniformBelow(n uint64, rng RandomSource) (uint64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | a count, whole number | how many values to pick from. | 1 or more |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `uint64`, `error`. A whole number from 0 to n minus 1. Each value has the same chance. This function has no float type, so it has no single-precision form.
- **Errors:** Cause: `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value). The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.UniformBelow(6, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%d\n", value)
```

```text
3
```

- **Method:** Throws away bits that would favour some values, so the result has no bias.

### `Shuffle`

- **In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.
- **Call:** `func Shuffle[V any](items []V, rng RandomSource) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `items` | `[]V` (any element type) | a list that you own | the list to mix. Any length that fits in a 64-bit count. | none |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `error`. Nothing. The list is changed in place. Each order has the same chance. This function has no float type, so it has no single-precision form.
- **Errors:** Cause: The list length does not fit in a 64-bit count, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
items := []int{1, 2, 3, 4, 5}
if err := sampling.Shuffle(items, rng); err != nil {
	panic(err)
}
fmt.Println(items)
```

```text
[2 1 4 5 3]
```

- **Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

### `Exponential`

- **In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.
- **Call:** `func Exponential[T Float](rate T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | `T` (`float32` or `float64`) | events per unit of time | how often events come. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A time above 0. Its average is 1 divided by the rate. Single precision: call `Exponential[float32]`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Exponential(2.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
0.353876
```

- **Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

### `Weibull`

- **In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.
- **Call:** `func Weibull[T Float](shape, scale T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `shape` | `T` (`float32` or `float64`) | no unit | below 1 means early failures, above 1 means wear out. | finite and above 0 |
  | `scale` | `T` (`float32` or `float64`) | same unit as the result | a typical lifetime. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A lifetime above 0. Single precision: call `Weibull[float32]`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Weibull(1.5, 10.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
7.94183
```

- **Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

### `Gumbel`

- **In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.
- **Call:** `func Gumbel[T Float](location, scale T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `location` | `T` (`float32` or `float64`) | any unit | the most likely value. | any finite number |
  | `scale` | `T` (`float32` or `float64`) | same unit | the spread. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. Any finite number. Single precision: call `Gumbel[float32]`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Gumbel(0.0, 1.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
0.387498
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `Logistic`

- **In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.
- **Call:** `func Logistic[T Float](location, scale T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `location` | `T` (`float32` or `float64`) | any unit | the centre. | any finite number |
  | `scale` | `T` (`float32` or `float64`) | same unit | the spread. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. Any finite number. Single precision: call `Logistic[float32]`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Logistic(0.0, 1.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
0.0289993
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `Cauchy`

- **In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.
- **Call:** `func Cauchy[T Float](location, scale T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `location` | `T` (`float32` or `float64`) | any unit | the centre. | any finite number |
  | `scale` | `T` (`float32` or `float64`) | same unit | the spread. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. Any finite number. The average of many results does not settle. Single precision: call `Cauchy[float32]`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Cauchy(0.0, 1.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
0.0227783
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `Pareto`

- **In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.
- **Call:** `func Pareto[T Float](shape, scale T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `shape` | `T` (`float32` or `float64`) | no unit | a higher value makes huge sizes rarer. | finite and above 0 |
  | `scale` | `T` (`float32` or `float64`) | same unit as the result | the smallest possible size. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A number at or above the scale. Single precision: call `Pareto[float32]`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Pareto(3.0, 2.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
2.53214
```

- **Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

### `StandardNormal`

- **In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.
- **Call:** `func StandardNormal[T Float](rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A finite number. Most results are between -3 and 3. Single precision: call `StandardNormal[float32]`.
- **Errors:** Cause: The random source is bad. The call returns `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.StandardNormal[float64](rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
0.616777
```

- **Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.

### `Normal`

- **In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.
- **Call:** `func Normal[T Float](mean, standardDeviation T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mean` | `T` (`float32` or `float64`) | any unit | the centre. | any finite number |
  | `standardDeviation` | `T` (`float32` or `float64`) | same unit | the spread. | finite and 0 or more |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A finite number. Single precision: call `Normal[float32]`.
- **Errors:** Cause: An input is outside its range, the result is too large, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Normal(10.0, 2.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
11.2336
```

- **Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

### `NormalTail`

- **In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.
- **Call:** `func NormalTail[T Float](a T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `T` (`float32` or `float64`) | same unit as the result, in standard deviations | the limit. | finite, from 0 to 2^32 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A number at or above `a`. Single precision: call `NormalTail[float32]`.
- **Errors:** Cause: `a` is not finite, is below 0 or is above 2^32. Or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.NormalTail(3.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
3.04116
```

- **Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

### `Gamma`

- **In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.
- **Call:** `func Gamma[T Float](shape, scale T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `shape` | `T` (`float32` or `float64`) | no unit | how many events, can be a fraction. | finite and above 0 |
  | `scale` | `T` (`float32` or `float64`) | unit of the result | the time for one event. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A number above 0. Single precision: call `Gamma[float32]`.
- **Errors:** Cause: An input is outside its range, the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Gamma(2.0, 3.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
7.78937
```

- **Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

### `Beta`

- **In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.
- **Call:** `func Beta[T Float](a, b T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `T` (`float32` or `float64`) | no unit | the first shape. | finite and above 0 |
  | `b` | `T` (`float32` or `float64`) | no unit | the second shape. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A number from 0 to 1. Single precision: call `Beta[float32]`.
- **Errors:** Cause: An input is outside its range, the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Beta(2.0, 5.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
0.516946
```

- **Method:** Draws two gamma numbers and divides the first by their sum.

### `ChiSquared`

- **In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.
- **Call:** `func ChiSquared[T Float](degreesOfFreedom T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `degreesOfFreedom` | `T` (`float32` or `float64`) | a count, may be a fraction | how many squares. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A number above 0. Single precision: call `ChiSquared[float32]`.
- **Errors:** Cause: An input is outside its range, the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.ChiSquared(4.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
5.19292
```

- **Method:** Draws a gamma number and doubles it.

### `StudentT`

- **In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.
- **Call:** `func StudentT[T Float](degreesOfFreedom T, rng RandomSource) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `degreesOfFreedom` | `T` (`float32` or `float64`) | a count, may be a fraction | a low value gives heavier tails. | finite and above 0 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `T`, `error`. A finite number. Single precision: call `StudentT[float32]`.
- **Errors:** Cause: An input is outside its range, the result is too large for the number type, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.StudentT(5.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
```

```text
0.45283
```

- **Method:** Divides a normal number by the square root of a scaled chi-squared number.

### `Bernoulli`

- **In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.
- **Call:** `func Bernoulli[T Float](p T, rng RandomSource) (bool, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` (`float32` or `float64`) | chance, no unit | the chance of true. | finite, from 0 to 1 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `bool`, `error`. true or false. Single precision: call `Bernoulli[float32]`.
- **Errors:** Cause: `p` is not finite or is outside 0 to 1. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Bernoulli(0.25, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%t\n", value)
```

```text
false
```

- **Method:** Compares random bits with the exact binary value of `p`.

### `BernoulliRatio`

- **In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.
- **Call:** `func BernoulliRatio(numerator, denominator uint64, rng RandomSource) (bool, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `numerator` | `uint64` | whole number | the top of the fraction. | 0 up to the denominator |
  | `denominator` | `uint64` | whole number | the bottom. | 1 or more |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `bool`, `error`. true or false. The chance of true is exactly numerator divided by denominator. This function has no float type, so it has no single-precision form.
- **Errors:** Cause: The denominator is 0, or the numerator is above the denominator. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.BernoulliRatio(1, 4, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%t\n", value)
```

```text
false
```

- **Method:** Picks a whole number below the denominator and tests if it is below the numerator.

### `Geometric`

- **In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.
- **Call:** `func Geometric[T Float](p T, rng RandomSource) (uint64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` (`float32` or `float64`) | chance, no unit | the chance of success in one try. | finite, above 0, up to 1 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `uint64`, `error`. A whole number, 0 or more. Single precision: call `Geometric[float32]`.
- **Errors:** Cause: `p` is not finite, is 0 or is above 1. Or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
value, err := sampling.Geometric(0.2, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%d\n", value)
```

```text
0
```

- **Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

### `AliasBuild`

- **In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.
- **Call:** `func AliasBuild(weights, threshold []uint64, alias, work []uint32) (uint64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `weights` | `[]uint64` | whole numbers, no unit | the weight of each item. | not empty, fewer than 2^32 items, sum from 1 to below 2^64 |
  | `threshold` | `[]uint64` | lists that you own | space for the table. Each must have one place for each weight. | none |
  | `alias` | `[]uint32` | lists that you own | space for the table. Each must have one place for each weight. | none |
  | `work` | `[]uint32` | lists that you own | space for the table. Each must have one place for each weight. | none |

- **Result:** `uint64`, `error`. The sum of the weights. The table is in `threshold` and `alias`. This function has no float type, so it has no single-precision form.
- **Errors:** Cause: The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs.
- **Example:**

```go
weights := []uint64{3, 1, 2}
threshold := make([]uint64, len(weights))
alias := make([]uint32, len(weights))
work := make([]uint32, len(weights))
total, err := sampling.AliasBuild(weights, threshold, alias, work)
if err != nil {
	panic(err)
}
fmt.Println(total, threshold, alias)
```

```text
6 [6 3 3] [0 2 0]
```

- **Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

### `AliasSample`

- **In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.
- **Call:** `func AliasSample(threshold []uint64, alias []uint32, total uint64, rng RandomSource) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `threshold` | `[]uint64` | the table from `alias_build` | not empty, same length. | none |
  | `alias` | `[]uint32` | the table from `alias_build` | not empty, same length. | none |
  | `total` | `uint64` | whole number | the sum from `alias_build`. | 1 or more |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `int`, `error`. The number of the chosen item, from 0. This function has no float type, so it has no single-precision form.
- **Errors:** Cause: The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
weights := []uint64{3, 1, 2}
threshold := make([]uint64, len(weights))
alias := make([]uint32, len(weights))
work := make([]uint32, len(weights))
total, err := sampling.AliasBuild(weights, threshold, alias, work)
if err != nil {
	panic(err)
}
index, err := sampling.AliasSample(threshold, alias, total, rng)
if err != nil {
	panic(err)
}
fmt.Println(index)
```

```text
2
```

- **Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

### `ChooseSorted`

- **In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.
- **Call:** `func ChooseSorted(n uint64, out []uint64, rng RandomSource) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | a count | the size of the population. | at least the length of `out` |
  | `out` | `[]uint64` | a list that you own | its length is k, the count to pick. | none |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `error`. The list `out` holds k different numbers in increasing order. This function has no float type, so it has no single-precision form.
- **Errors:** Cause: The length of `out` is above `n`, or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
out := make([]uint64, 4)
if err := sampling.ChooseSorted(10, out, rng); err != nil {
	panic(err)
}
fmt.Println(out)
```

```text
[3 4 5 8]
```

- **Method:** Floyd method: it gives each group of k the same chance.

### `ReservoirOffer`

- **In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.
- **Call:** `func ReservoirOffer(items []uint64, seen *uint64, item uint64, rng RandomSource) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `items` | `[]uint64` | a list that you own | the sample. | not empty |
  | `seen` | `*uint64` | a count | how many items you offered before. Start at 0. | below the largest 64-bit number |
  | `item` | `uint64` | a whole number | the new item. | none |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `error`. Nothing. `items` and `seen` change in place. This function has no float type, so it has no single-precision form.
- **Errors:** Cause: `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoConvergenceError` (`errors.Is(err, sampling.ErrNoConvergence)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```go
rng := &source{state: 1}
items := make([]uint64, 3)
var seen uint64
for item := uint64(1); item <= 10; item++ {
	if err := sampling.ReservoirOffer(items, &seen, item, rng); err != nil {
		panic(err)
	}
}
fmt.Println(items, seen)
```

```text
[1 2 4] 10
```

- **Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

### `WeightedReservoirOffer`

- **In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.
- **Call:** `func WeightedReservoirOffer[T Float](items []uint64, keys []T, length *int, item uint64, weight T, rng RandomSource) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `items` | `[]uint64` | a list that you own | the sample. | not empty |
  | `keys` | `[]T` | a list that you own | same length as `items`. | none |
  | `length` | `*int` | a count | how many places are in use. Start at 0. | not above the length of `items` |
  | `item` | `uint64` | a whole number | the new item. | none |
  | `weight` | `T` (`float32` or `float64`) | no unit | how much the item counts. | finite and 0 or more |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `error`. Nothing. The lists and `len` change in place. Single precision: call `WeightedReservoirOffer[float32]`.
- **Errors:** Cause: `items` is empty, `keys` has a different length, `len` is too large, or `weight` is not finite or is below 0. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`) or `*NoValueError` (`errors.Is(err, sampling.ErrNoValue)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input; for a result that is too large, use smaller inputs.
- **Example:**

```go
rng := &source{state: 1}
items := make([]uint64, 3)
keys := make([]float64, 3)
length := 0
for item := uint64(1); item <= 5; item++ {
	if err := sampling.WeightedReservoirOffer(items, keys, &length, item, float64(item), rng); err != nil {
		panic(err)
	}
}
fmt.Println(items, length)
```

```text
[1 5 4] 3
```

- **Method:** Gives each item a random key from its weight and keeps the items with the best keys.

### `Stratified`

- **In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.
- **Call:** `func Stratified[T Float](out []T, rng RandomSource) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `[]T` | a list that you own | its length is the number of parts. | from 1 to below 2^32 |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `error`. The list `out` holds one point in each part, in random order. Single precision: call `Stratified[float32]`.
- **Errors:** Cause: The length of `out` is 0 or 2^32 or more. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input.
- **Example:**

```go
rng := &source{state: 1}
out := make([]float64, 4)
if err := sampling.Stratified(out, rng); err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", out)
```

```text
[0.14164 0.436445 0.742751 0.86109]
```

- **Method:** Draws one random point in each part, then mixes the order.

### `LatinHypercube`

- **In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.
- **Call:** `func LatinHypercube[T Float](n int, out []T, perm []uint32, rng RandomSource) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | a count | the number of points. | from 1 to below 2^32 |
  | `out` | `[]T` | a list that you own | the points. Its length is a multiple of `n`, at least `n`. | none |
  | `perm` | `[]uint32` | a list that you own | work space with `n` places. | none |
  | `rng` | `RandomSource` | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `error`. The list `out` holds the points. Each dimension has one point in each of `n` equal parts. Single precision: call `LatinHypercube[float32]`.
- **Errors:** Cause: `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`. The call returns `*InvalidInputError` (`errors.Is(err, sampling.ErrInvalidInput)`). To correct it: for an invalid input, read `Name` and `Reason` of the error and correct that input.
- **Example:**

```go
rng := &source{state: 1}
out := make([]float64, 6)
perm := make([]uint32, 3)
if err := sampling.LatinHypercube(3, out, perm, rng); err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", out)
```

```text
[0.323668 0.174356 0.814786 0.428503 0.481422 0.931332]
```

- **Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

## Errors

A nil error means success. Each call checks its inputs in argument order before it draws. Always check the error: a failure while it samples can leave partial results in a buffer.

| Test with `errors.Is` | Type for `errors.As` | Fields | Message |
|---|---|---|---|
| `sampling.ErrInvalidInput` | `*sampling.InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `sampling.ErrNoValue` | `*sampling.NoValueError` | `Reason` | `no value: {reason}` |
| `sampling.ErrNoConvergence` | `*sampling.NoConvergenceError` | `Reason` | `no convergence: {reason}` |

- `InvalidInputError` means that an argument is not allowed. `Name` names the argument. Correct that argument.
- `NoValueError` means that the result has no finite value that the number type can hold. Use smaller inputs.
- `NoConvergenceError` means that a loop reached its round limit. A random source that repeats one value causes this. Use a better source.
- `errors.Is` also works on wrapped errors.

## Number types

- `Float` is the type set `~float32 | ~float64`. Named types are allowed.
- Write `sampling.UniformOpen[float32](bits)` or `[float64](bits)` to choose the type. Go infers the type from the arguments of most other functions. A function such as `StandardNormal` has no float argument, so give the type: `sampling.StandardNormal[float64](rng)`.
- Counts and indices are `uint64`, `uint32` or `int`, as each call shows. They have no unit.
- `RandomSource` is an interface with the method `NextU64() uint64`. It must give independent uniform 64-bit words. The quality of the source sets the quality of the samples.
- The package gives no production source. Use a separate source and separate buffers for each goroutine.
- For `float32`, Go does the math in `float64` and rounds the result.

## Accuracy

The Go code takes the same steps as the Rust crate. Go `math` functions differ from `libm` of the Rust crate, so a result can differ from Rust in the last bits. The tests replay the same random words and compare each result with a value from an independent high-precision method. Every result stays within the bound of its row. The bound is a small multiple of the machine epsilon (the size of one rounding step) times the size of the value, and whole-number results must be exactly equal. So the largest error that the tests allow is that bound. The file [docs/validation-report.json](https://github.com/ricemath/ricemath-sampling/blob/main/docs/validation-report.json) lists, for each function, the rows that were compared and the worst case.

The batch functions are in the Rust library only.
Not in this language: uniform_open_batch, stratified_batch, batch_kernel

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md).

### Unreleased

- The Go module is not released. `go get` does not work yet. Build it from a checkout, as the Install section shows.

### Rust 0.1.1 (2026-12-09)

- The crate `ricemath-sampling` on crates.io is updated. The functions of 0.1.0 stay the same. The Go code follows this crate version, 0.1.1.

### Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-sampling` on crates.io. It has all the samplers that this page lists.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sampling/issues).

## Technical notes

These notes are for people who work on the library.

- The Go code is a port of the Rust crate and uses only the Go standard library. Go `math` functions differ from `libm`, so results can differ from Rust in the last bits. Products that feed a sum are written `T(x*y) + z`, so that no fused multiply-add changes the result on some processors.
- The optional package `ricemath.com/sampling/cgo` (imported as `samplingcgo`) calls the C library and gives the Rust results for the same words. It needs cgo, a C compiler and the static library from `cargo build --release -p ricemath-sampling-capi`. With `CGO_ENABLED=0` only its documentation is built.
- `tools/gate.sh` runs the checks from the repository root. Its Go steps are `go build`, `gofumpt`, `goimports`, `go vet`, `staticcheck`, `golangci-lint`, the tests with `-race`, a benchmark smoke run, and cross builds for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and `linux/s390x`.
- The tests in this folder compare the results with checked tables and run the example blocks of this page.
- Each release is the git tag `go/v<version>`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- More detail is in [docs/go.md](https://github.com/ricemath/ricemath-sampling/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
