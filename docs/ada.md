# ricemath-sampling for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

## In plain words

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns. The Ada package checks every input before it draws a number. A bad input gives an error value, never a crash. You can make Float or Long_Float numbers with the same code.

## Install

The package is not in the Alire index yet. Use a copy of this repository. In your crate, run `alr with ricemath_sampling --use=<path of the copy>/ada`. The name `ricemath_sampling` is the crate name in `ada/alire.toml`.

Or, with `gprbuild`, add the project file `ada/ricemath_sampling.gpr` of the copy to yours:

```ada
with "path/to/ricemath-sampling/ada/ricemath_sampling.gpr";
```

Use a compiler for Ada 2022, for example GNAT 14 or newer. The library has no other dependency.

## How to use it

Each sampler is a generic package. You make an instance for your float type, then call the functions. You supply the random bits: extend `Random_Source` and write `Next_U64`. The library does not give a generator. The quality of your source sets the quality of the numbers.

```ada
with Ricemath_Sampling;               use Ricemath_Sampling;
with Ricemath_Sampling.Uniform;
with Ricemath_Sampling.Inversion;
with Ricemath_Sampling.Directional;
with Ricemath_Sampling.Normal;
with Ricemath_Sampling.Gamma;
with Ricemath_Sampling.Bernoulli;
with Ricemath_Sampling.Alias;
with Ricemath_Sampling.Subset;
with Ricemath_Sampling.Weighted_Reservoir;
with Ricemath_Sampling.Stratified;

package U   is new Ricemath_Sampling.Uniform (Long_Float);
package I   is new Ricemath_Sampling.Inversion (Long_Float, U);
package D   is new Ricemath_Sampling.Directional (Long_Float, U);
package N   is new Ricemath_Sampling.Normal (Long_Float, U);
package G   is new Ricemath_Sampling.Gamma (Long_Float, U, N);
package B   is new Ricemath_Sampling.Bernoulli (Long_Float, U, N, G);
package A   is new Ricemath_Sampling.Alias (Long_Float, U);
package Sub is new Ricemath_Sampling.Subset (Long_Float, U, N, G, B);
package W   is new Ricemath_Sampling.Weighted_Reservoir (Long_Float, U);
package Str is new Ricemath_Sampling.Stratified (Long_Float, U);
```

The examples in the sections below use these names. `R` is an object of your type, which extends `U.Random_Source`. In the lists of inputs, `rng` means the parameter `R`. Names in the lists of inputs are written as in the Ada call.

## Errors

A function that gives one value returns a record with the fields `Err` and `Value`. A procedure has an `Err` parameter. `Err.Kind` is `Ok` when all went well. Else it is `Invalid_Input` (with `Name` and `Reason`), `No_Value` or `No_Convergence`. `Display (Err)` gives the text, for example `invalid input rate: must be finite and positive`. These texts are the same as in the Rust crate. The library checks all inputs in order, before it draws a number. After an error, a list that you own can hold partial results.

## Units

The library does not use unit types. Locations, scales and samples have the unit of your quantity. Rates have the inverse unit. Probabilities, shapes, degrees of freedom, counts and indices have no unit. Each section tells you the unit of its numbers.

## Functions

## Random numbers and shuffling

### `Next_U64`

**In plain words:** The function that you write. It gives 64 random bits each time the library asks. The library does not check its quality.

**Ada call** (package `Ricemath_Sampling.Uniform`):

```ada
function Next_U64 (R : in out Random_Source) return U64 is abstract;
```

**Inputs:**

- `R` (your source type): the state of your generator.

**Units:** Dimensionless 64-bit words.

**Result:** 64 random bits.

**It fails when:** It must never fail. Give independent uniform words.

**Example:**

```ada
type Counter is new U.Random_Source with null record;
overriding function Next_U64 (R : in out Counter) return U.U64;
```

### `Uniform_Open`

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Ada call** (package `Ricemath_Sampling.Uniform`):

```ada
function Uniform_Open (Bits : U64) return Real;
```

**Inputs:**

- `bits` (64 random bits, any value): the random bits to turn into a number.

**Units:** Dimensionless, strictly between 0 and 1.

**Result:** A number strictly between 0 and 1.

**It fails when:** It never fails.

**Example:**

```ada
X : constant Long_Float := U.Uniform_Open (16#8000_0000_0000_0000#);
```

### `Uniform_Fine`

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Ada call** (package `Ricemath_Sampling.Uniform`):

```ada
function Uniform_Fine (R : in out Random_Source'Class) return Real;
```

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Dimensionless, strictly between 0 and 1.

**Result:** A number above 0 and below 1. Very small values occur with the right chance.

**It fails when:** It never fails.

**Example:**

```ada
X : constant Long_Float := U.Uniform_Fine (R);
```

### `Uniform_Below`

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Ada call** (package `Ricemath_Sampling.Uniform`):

```ada
function Uniform_Below (N : U64; R : in out Random_Source'Class) return Integer_Result;
```

**Inputs:**

- `n` (a count, whole number): how many values to pick from. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Dimensionless count or index.

**Result:** A whole number from 0 to n minus 1. Each value has the same chance.

**It fails when:** `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value).

**Example:**

```ada
Roll : constant U.Integer_Result := U.Uniform_Below (6, R);
```

### `Shuffle`

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Ada call** (package `Ricemath_Sampling.Uniform`):

```ada
generic
   type Item is private;
   type Item_Array is array (Natural range <>) of Item;
procedure Shuffle (Items : in out Item_Array; R : in out Random_Source'Class; Err : out Error);
```

**Inputs:**

- `items` (a list that you own): the list to mix. Any length that fits in a 64-bit count.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Items keep their own unit.

**Result:** Nothing. The list is changed in place. Each order has the same chance.

**It fails when:** The list length does not fit in a 64-bit count, or the random source is bad.

**Example:**

```ada
type Deck is array (Natural range <>) of Integer;
procedure Shuffle_Deck is new U.Shuffle (Integer, Deck);
Cards : Deck (0 .. 4) := [1, 2, 3, 4, 5];
Err   : Error;
...
Shuffle_Deck (Cards, R, Err);
```

## Waiting times and other inversion patterns

### `Exponential`

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Ada call** (package `Ricemath_Sampling.Inversion`):

```ada
function Exponential (Rate : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `rate` (events per unit of time): how often events come. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Rate has inverse units. The result has the unit of 1 / Rate.

**Result:** A time above 0. Its average is 1 divided by the rate.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Example:**

```ada
Wait : constant I.Result := I.Exponential (0.5, R);
```

### `Weibull`

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Ada call** (package `Ricemath_Sampling.Inversion`):

```ada
function Weibull (Shape, Scale : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `shape` (no unit): below 1 means early failures, above 1 means wear out. Allowed: finite and above 0.
- `scale` (same unit as the result): a typical lifetime. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Shape has no unit. Scale and the result share one unit.

**Result:** A lifetime above 0.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Example:**

```ada
Life : constant I.Result := I.Weibull (1.5, 100.0, R);
```

### `Gumbel`

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Ada call** (package `Ricemath_Sampling.Inversion`):

```ada
function Gumbel (Location, Scale : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `location` (any unit): the most likely value. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Location, Scale and the result share one unit.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Example:**

```ada
Peak : constant I.Result := I.Gumbel (10.0, 2.0, R);
```

### `Logistic`

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Ada call** (package `Ricemath_Sampling.Inversion`):

```ada
function Logistic (Location, Scale : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Location, Scale and the result share one unit.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Example:**

```ada
X : constant I.Result := I.Logistic (0.0, 1.0, R);
```

### `Cauchy`

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Ada call** (package `Ricemath_Sampling.Inversion`):

```ada
function Cauchy (Location, Scale : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Location, Scale and the result share one unit.

**Result:** Any finite number. The average of many results does not settle.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Example:**

```ada
X : constant I.Result := I.Cauchy (0.0, 1.0, R);
```

### `Pareto`

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Ada call** (package `Ricemath_Sampling.Inversion`):

```ada
function Pareto (Shape, Scale : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `shape` (no unit): a higher value makes huge sizes rarer. Allowed: finite and above 0.
- `scale` (same unit as the result): the smallest possible size. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Shape has no unit. Scale and the result share one unit.

**Result:** A number at or above the scale.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Example:**

```ada
X : constant I.Result := I.Pareto (3.0, 1.0, R);
```

## Random directions on a circle

### `Von_Mises`

**In plain words:** Gives you a random direction as an angle, with a preferred angle and a spread that you set. Concentration 0 gives any direction with equal chance. A large concentration gives angles close to the preferred angle.

**Ada call** (package `Ricemath_Sampling.Directional`):

```ada
function Von_Mises (Location, Concentration : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `location` (radians): the preferred angle. Allowed: finite.
- `concentration` (no unit): the spread. Allowed: finite, 0 or above, and at most 1e15.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Location and the result are in radians. Concentration has no unit.

**Result:** An angle in radians above -pi and at most pi. The record has the fields `Err` and `Value`.

**It fails when:** `location` or `concentration` is outside its range (`Invalid_Input`, checked before any draw), or the random source never gives an accepted try in 10000 tries (`No_Convergence`).

**Example:**

```ada
Angle : constant D.Result := D.Von_Mises (0.0, 2.0, R);
```

## Bell curve

### `Standard_Normal`

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Ada call** (package `Ricemath_Sampling.Normal`):

```ada
function Standard_Normal (R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Dimensionless: mean 0, standard deviation 1.

**Result:** A finite number. Most results are between -3 and 3.

**It fails when:** The random source is bad.

**Example:**

```ada
Z : constant N.Result := N.Standard_Normal (R);
```

### `Normal`

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Ada call** (package `Ricemath_Sampling.Normal`):

```ada
function Normal (Mean, Standard_Deviation : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `mean` (any unit): the centre. Allowed: any finite number.
- `standard_deviation` (same unit): the spread. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Mean, Standard_Deviation and the result share one unit.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large, or the random source is bad.

**Example:**

```ada
Height : constant N.Result := N.Normal (170.0, 8.0, R);
```

### `Normal_Tail`

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Ada call** (package `Ricemath_Sampling.Normal`):

```ada
function Normal_Tail (A : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `a` (same unit as the result, in standard deviations): the limit. Allowed: finite, from 0 to 2^32.

**Units:** Dimensionless. The result is at least A.

**Result:** A number at or above `a`.

**It fails when:** `a` is not finite, is below 0 or is above 2^32. Or the random source is bad.

**Example:**

```ada
Z : constant N.Result := N.Normal_Tail (3.0, R);
```

### `Normal_Truncated`

**In plain words:** Gives you one standard bell-curve number that must lie between two limits.

**Ada call** (package `Ricemath_Sampling.Normal`):

```ada
function Normal_Truncated (Lower, Upper : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `Lower`, `Upper` (no unit): the limits. Allowed: not NaN, and `Upper` above `Lower`.
- `R`: the random source.

**Units:** Dimensionless: a standard normal inside [Lower, Upper].

**Result:** A number in [Lower, Upper].

**It fails when:** `Lower` or `Upper` is NaN, or `Upper` is not above `Lower` (`invalid input`). Or the loop does not end (`no convergence`).

**Example:**

```ada
Z : constant N.Result := N.Normal_Truncated (-1.0, 2.0, R);
```

### `Normal_Between`

**In plain words:** Gives you one bell-curve number with your mean and spread that must lie between two limits.

**Ada call** (package `Ricemath_Sampling.Normal`):

```ada
function Normal_Between (Mean, Std_Dev, Lower, Upper : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `Mean`, `Std_Dev` (one unit): the centre and the spread. Allowed: finite, `Std_Dev` 0 or more.
- `Lower`, `Upper` (same unit): the limits.
- `R`: the random source.

**Units:** All four numbers and the result share one unit.

**Result:** A number in [Lower, Upper], in the unit of `Mean`.

**It fails when:** `Mean` or `Std_Dev` is not valid, or the limits are not valid (`invalid input`). The result is not finite (`no value`). Or the loop does not end (`no convergence`).

**Example:**

```ada
X : constant N.Result := N.Normal_Between (170.0, 8.0, 150.0, 190.0, R);
```

## Vectors of normal numbers

### `Cholesky_Lower`

**In plain words:** Takes a covariance matrix (how several numbers vary and move together) and gives you its lower-triangle factor. You use the factor for each sample of `Multivariate_Normal`. It draws no random number.

**Ada call** (package `Ricemath_Sampling.Normal`):

```ada
procedure Cholesky_Lower (Covariance : Real_Array; N : Natural; Lower : out Real_Array; Err : out Error);
```

**Inputs:**

- `Covariance` (unit squared): an `N` by `N` matrix, row by row, in one list. Allowed: finite, exactly symmetric, positive definite.
- `N` (no unit): the number of rows. Allowed: 1 or more.
- `Lower`: your list for the result, with `N * N` entries.

**Units:** The unit of `Lower` is the root of the unit of `Covariance`, that is the unit of the deviation. The part above the diagonal is 0.

**Result:** Nothing. `Lower` is set, and `Err` tells if it worked.

**It fails when:** `N` is 0, a list has the wrong length, `Covariance` is not finite, not exactly symmetric or not positive definite (`invalid input`).

**Example:**

```ada
Lower : N.Real_Array (0 .. 3);
Err   : Error;
...
N.Cholesky_Lower ([4.0, 2.0, 2.0, 5.0], 2, Lower, Err);
--  Lower = [2.0, 0.0, 1.0, 2.0]; for [1.0, 2.0, 2.0, 1.0] Err is
--  "invalid input covariance: must be positive definite"
```

### `Multivariate_Normal`

**In plain words:** Gives you one random point of several numbers that vary together, with the means and the spread that you choose. Use it for linked measurements, such as height and weight.

**Ada call** (package `Ricemath_Sampling.Normal`):

```ada
procedure Multivariate_Normal (Mean : Real_Array; Lower : Real_Array; Out_Values : out Real_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `Mean` (any unit): the centres, one for each number. Allowed: not empty, finite.
- `Lower` (the unit of the deviation): the factor from `Cholesky_Lower`, row by row, with `Mean'Length` squared entries. Allowed: finite, each diagonal entry above 0.
- `Out_Values`: your list for the result. It has the length of `Mean`.
- `R`: the random source.

**Units:** `Mean`, `Out_Values` and the unit of the variable are the same.

**Result:** Nothing. `Out_Values` is set, and `Err` tells if it worked. The method draws one normal number for each entry in index order, then computes `Mean + Lower * z`.

**It fails when:** `Mean`, `Lower` or the length of `Out_Values` is not valid (`invalid input`, no number is drawn). A result is not finite (`no value`). Or the loop does not end (`no convergence`).

**Example:**

```ada
M : N.Real_Array (0 .. 1);
...
N.Multivariate_Normal ([1.0, 2.0], Lower, M, R, Err);
--  with the source of this page, state 1, and Lower from above:
--  M = [2.23355343094182, 5.16718574182281]
```

### `Unit_Sphere`

**In plain words:** Gives you a random direction: a point on the surface of a sphere with radius 1, in as many dimensions as the length of your list.

**Ada call** (package `Ricemath_Sampling.Normal`):

```ada
procedure Unit_Sphere (Out_Values : out Real_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `Out_Values`: your list for the result. Its length is the number of dimensions. Allowed: 1 or more.
- `R`: the random source.

**Units:** Dimensionless. The squares of the values add up to 1.

**Result:** Nothing. `Out_Values` is set, and `Err` tells if it worked. The method draws a normal number for each entry and divides by the norm.

**It fails when:** `Out_Values` is empty (`invalid input`, no number is drawn). Or every try gives a zero norm (`no convergence`).

**Example:**

```ada
S : N.Real_Array (0 .. 2);
...
N.Unit_Sphere (S, R, Err);
--  state 1: S = [-0.783488765930240, -0.576661956962975, -0.231530432238920]
```

### `Unit_Ball`

**In plain words:** Gives you a random point inside a ball with radius 1, in as many dimensions as the length of your list. Points are spread evenly through the volume.

**Ada call** (package `Ricemath_Sampling.Normal`):

```ada
procedure Unit_Ball (Out_Values : out Real_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `Out_Values`: your list for the result. Its length is the number of dimensions. Allowed: 1 or more.
- `R`: the random source.

**Units:** Dimensionless. The squares of the values add up to 1 or less.

**Result:** Nothing. `Out_Values` is set, and `Err` tells if it worked. The method draws a point as `Unit_Sphere` does, then one more word to scale it by `exp(ln(u) / d)`.

**It fails when:** the same as `Unit_Sphere`.

**Example:**

```ada
B : N.Real_Array (0 .. 1);
...
N.Unit_Ball (B, R, Err);
--  state 1: B = [0.520726989795497, 0.501906945508330]
```

## Gamma family

### `Gamma`

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Ada call** (package `Ricemath_Sampling.Gamma`):

```ada
function Gamma (Shape, Scale : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `shape` (no unit): how many events, can be a fraction. Allowed: finite and above 0.
- `scale` (unit of the result): the time for one event. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Shape has no unit. Scale and the result share one unit.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Example:**

```ada
Rain : constant G.Result := G.Gamma (2.0, 5.0, R);
```

### `Beta`

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Ada call** (package `Ricemath_Sampling.Gamma`):

```ada
function Beta (A, B : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `a` (no unit): the first shape. Allowed: finite and above 0.
- `b` (no unit): the second shape. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Dimensionless, between 0 and 1.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Example:**

```ada
P : constant G.Result := G.Beta (2.0, 5.0, R);
```

### `Chi_Squared`

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Ada call** (package `Ricemath_Sampling.Gamma`):

```ada
function Chi_Squared (Degrees_Of_Freedom : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): how many squares. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Dimensionless.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Example:**

```ada
Q : constant G.Result := G.Chi_Squared (4.0, R);
```

### `Student_T`

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Ada call** (package `Ricemath_Sampling.Gamma`):

```ada
function Student_T (Degrees_Of_Freedom : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): a low value gives heavier tails. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Dimensionless.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Example:**

```ada
T : constant G.Result := G.Student_T (5.0, R);
```

### `Fisher_F`

**In plain words:** Gives you one number from the F pattern, the ratio of two spreads. Use it in tests of variance.

**Ada call** (package `Ricemath_Sampling.Gamma`):

```ada
function Fisher_F (D1, D2 : Real; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `D1`, `D2` (no unit): the two degrees of freedom. Allowed: finite and above 0.
- `R`: the random source.

**Units:** Dimensionless.

**Result:** A number above 0, without a unit.

**It fails when:** `D1` or `D2` is not valid (`invalid input`), or a step gives a value that is not finite (`no value`).

**Example:**

```ada
F : constant G.Result := G.Fisher_F (3.0, 8.0, R);
```

### `Dirichlet`

**In plain words:** Gives you a list of shares that add up to 1. A bigger `Alpha` gives a bigger share.

**Ada call** (package `Ricemath_Sampling.Gamma`):

```ada
procedure Dirichlet (Alpha : Real_Array; Out_Values : out Real_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `Alpha` (no unit): one shape for each share. Allowed: not empty, each finite and above 0.
- `Out_Values`: your list for the result. It has the same length as `Alpha`.
- `R`: the random source.

**Units:** Dimensionless. The values in Out_Values add up to 1.

**Result:** Nothing. `Out_Values` is set, and `Err` tells if it worked.

**It fails when:** `Alpha` is empty or has a bad value, or the lengths differ (`invalid input`).

**Example:**

```ada
Alpha : constant G.Real_Array := [1.0, 2.0, 3.0];
Shares : G.Real_Array (0 .. 2);
Err    : Error;
...
G.Dirichlet (Alpha, Shares, R, Err);
```

## Counts and yes or no

### `Bernoulli`

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Ada call** (package `Ricemath_Sampling.Bernoulli`):

```ada
function Bernoulli (P : Real; R : in out U.Random_Source'Class) return Trial_Result;
```

**Inputs:**

- `p` (chance, no unit): the chance of true. Allowed: finite, from 0 to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** P is a probability, without a unit.

**Result:** true or false.

**It fails when:** `p` is not finite or is outside 0 to 1.

**Example:**

```ada
Hit : constant B.Trial_Result := B.Bernoulli (0.25, R);
```

### `Bernoulli_Ratio`

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Ada call** (package `Ricemath_Sampling.Bernoulli`):

```ada
function Bernoulli_Ratio (Numerator, Denominator : U64; R : in out U.Random_Source'Class) return Trial_Result;
```

**Inputs:**

- `numerator` (whole number): the top of the fraction. Allowed: 0 up to the denominator.
- `denominator` (whole number): the bottom. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Whole numbers, without a unit.

**Result:** true or false. The chance of true is exactly numerator divided by denominator.

**It fails when:** The denominator is 0, or the numerator is above the denominator.

**Example:**

```ada
Hit : constant B.Trial_Result := B.Bernoulli_Ratio (1, 3, R);
```

### `Geometric`

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Ada call** (package `Ricemath_Sampling.Bernoulli`):

```ada
function Geometric (P : Real; R : in out U.Random_Source'Class) return Count_Result;
```

**Inputs:**

- `p` (chance, no unit): the chance of success in one try. Allowed: finite, above 0, up to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** P is a probability. The result counts failures, without a unit.

**Result:** A whole number, 0 or more.

**It fails when:** `p` is not finite, is 0 or is above 1. Or the random source is bad.

**Example:**

```ada
Tries : constant B.Count_Result := B.Geometric (0.2, R);
```

### `Poisson`

**In plain words:** Gives you a count of events that happen in a fixed time, for a known average.

**Ada call** (package `Ricemath_Sampling.Bernoulli`):

```ada
function Poisson (Mean : Real; R : in out U.Random_Source'Class) return Count_Result;
```

**Inputs:**

- `Mean` (a count): the average. Allowed: finite and 0 or more.
- `R`: the random source.

**Units:** Mean and the result are counts, without a unit.

**Result:** A whole number.

**It fails when:** `Mean` is not finite or is below 0 (`invalid input`), or the loop does not end (`no convergence`).

**Example:**

```ada
Calls : constant B.Count_Result := B.Poisson (4.5, R);
```

### `Binomial`

**In plain words:** Gives you the number of successes in a set of trials with the same chance.

**Ada call** (package `Ricemath_Sampling.Bernoulli`):

```ada
function Binomial (N_Trials : U64; P : Real; R : in out U.Random_Source'Class) return Count_Result;
```

**Inputs:**

- `N_Trials` (a count): the number of trials.
- `P` (probability): the chance of each success. Allowed: from 0 to 1.
- `R`: the random source.

**Units:** N_Trials and the result are counts. P is a probability.

**Result:** A whole number from 0 to `N_Trials`.

**It fails when:** `P` is not in [0, 1] (`invalid input`), or the loop does not end (`no convergence`).

**Example:**

```ada
Wins : constant B.Count_Result := B.Binomial (20, 0.3, R);
```

### `Hypergeometric`

**In plain words:** Gives you the number of marked items in a draw without return from a known pool.

**Ada call** (package `Ricemath_Sampling.Bernoulli`):

```ada
function Hypergeometric (Population, Successes, Draws : U64; R : in out U.Random_Source'Class) return Count_Result;
```

**Inputs:**

- `Population` (a count): the size of the pool.
- `Successes` (a count): the marked items. Allowed: not above `Population`.
- `Draws` (a count): the items taken. Allowed: not above `Population`.
- `R`: the random source.

**Units:** All three numbers and the result are counts.

**Result:** A whole number.

**It fails when:** `Successes` or `Draws` is above `Population` (`invalid input`), or the loop does not end (`no convergence`).

**Example:**

```ada
Reds : constant B.Count_Result := B.Hypergeometric (50, 10, 5, R);
```

### `Multinomial`

**In plain words:** Splits a number of trials over several classes, each with its own weight.

**Ada call** (package `Ricemath_Sampling.Bernoulli`):

```ada
procedure Multinomial (N_Trials : U64; Weights : G.Real_Array; Out_Counts : in out Count_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `N_Trials` (a count): the number of trials.
- `Weights` (one unit): the weight of each class. Allowed: not empty, finite, 0 or more, not all 0.
- `Out_Counts`: your list for the counts. It has the same length as `Weights`.
- `R`: the random source.

**Units:** Weights share one unit. Counts have no unit.

**Result:** Nothing. `Out_Counts` is set and adds up to `N_Trials`.

**It fails when:** `Weights` is not valid, or the lengths differ (`invalid input`).

**Example:**

```ada
Weights : constant G.Real_Array := [1.0, 1.0, 2.0];
Counts  : B.Count_Array (0 .. 2) := [others => 0];
Err     : Error;
...
B.Multinomial (100, Weights, Counts, R, Err);
```

## Unequal choices

### `Alias_Build`

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Ada call** (package `Ricemath_Sampling.Alias`):

```ada
function Alias_Build (Weights : Weight_Array; Threshold : in out Weight_Array; Alias : in out Index_Array; Work : in out Index_Array) return Result;
```

**Inputs:**

- `weights` (whole numbers, no unit): the weight of each item. Allowed: not empty, fewer than 2^32 items, sum from 1 to below 2^64.
- `threshold`, `alias`, `work` (lists that you own): space for the table. Each must have one place for each weight.

**Units:** Weights are whole numbers with one unit. Indexes have no unit.

**Result:** The sum of the weights. The table is in `threshold` and `alias`.

**It fails when:** The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length.

**Example:**

```ada
Weights   : constant A.Weight_Array := [1, 2, 3];
Threshold : A.Weight_Array (0 .. 2);
Alias, Work : A.Index_Array (0 .. 2);
Built     : constant A.Result := A.Alias_Build (Weights, Threshold, Alias, Work);
```

### `Alias_Sample`

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Ada call** (package `Ricemath_Sampling.Alias`):

```ada
function Alias_Sample (Threshold : Weight_Array; Alias : Index_Array; Total : U64; R : in out U.Random_Source'Class) return Result;
```

**Inputs:**

- `threshold` and `alias` (the table from `alias_build`): not empty, same length.
- `total` (whole number): the sum from `alias_build`. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** The result is an index, without a unit.

**Result:** The number of the chosen item, from 0.

**It fails when:** The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad.

**Example:**

```ada
Pick : constant A.Result := A.Alias_Sample (Threshold, Alias, Built.Value, R);
```

### `Alias_Weights_From_Float`

**In plain words:** Turns float weights into whole-number weights that keep their ratios, so that you can build an alias table.

**Ada call** (package `Ricemath_Sampling.Alias`):

```ada
function Alias_Weights_From_Float (Weights : Real_Array; Scaled : in out Weight_Array) return Result;
```

**Inputs:**

- `Weights` (one unit): float weights. Allowed: not empty, finite, 0 or more, not all 0.
- `Scaled`: your list for the whole numbers. It has the same length as `Weights`.

**Units:** Weights share one unit. Scaled values are whole numbers.

**Result:** `Value` is the count of weights that lost low bits.

**It fails when:** `Weights` is empty, has a bad value, is all 0, or the scaled sum is too big. Or `Scaled` has a different length (`invalid input`).

**Example:**

```ada
Scaled : A.Weight_Array (0 .. 2);
Lost   : constant A.Result := A.Alias_Weights_From_Float ([0.5, 1.5, 2.0], Scaled);
```

### `Alias_Build_Float`

**In plain words:** Builds an alias table from float weights in one call.

**Ada call** (package `Ricemath_Sampling.Alias`):

```ada
function Alias_Build_Float (Weights : Real_Array; Scaled, Threshold : in out Weight_Array; Alias, Work : in out Index_Array) return Result;
```

**Inputs:**

- `Weights` (one unit): float weights.
- `Scaled`, `Threshold`, `Alias`, `Work`: your lists, each with the same length as `Weights`.

**Units:** Weights share one unit.

**Result:** `Value` is the total of the scaled weights. Pass it to `Alias_Sample`.

**It fails when:** The errors of `Alias_Weights_From_Float` and of `Alias_Build`.

**Example:**

```ada
Built : constant A.Result := A.Alias_Build_Float ([0.5, 1.5, 2.0], Scaled, Threshold, Alias, Work);
```

## Subsets and streams

### `Choose_Sorted`

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Ada call** (package `Ricemath_Sampling.Subset`):

```ada
procedure Choose_Sorted (Population : U64; Out_Values : in out U64_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `n` (a count): the size of the population. Allowed: at least the length of `out`.
- `out` (a list that you own): its length is k, the count to pick.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Counts and indices, without a unit.

**Result:** The list `out` holds k different numbers in increasing order.

**It fails when:** The length of `out` is above `n`, or the random source is bad.

**Example:**

```ada
Pick : Sub.U64_Array (0 .. 2);
Err  : Error;
...
Sub.Choose_Sorted (10, Pick, R, Err);
```

### `Reservoir_Offer`

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Ada call** (package `Ricemath_Sampling.Subset`):

```ada
procedure Reservoir_Offer (Items : in out U64_Array; Seen : in out U64; Item : U64; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `seen` (a count): how many items you offered before. Start at 0. Allowed: below the largest 64-bit number.
- `item` (a whole number): the new item.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Counts and indices, without a unit.

**Result:** Nothing. `items` and `seen` change in place.

**It fails when:** `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad.

**Example:**

```ada
Items : Sub.U64_Array (0 .. 9) := [others => 0];
Seen  : Sub.U64 := 0;
Err   : Error;
...
Sub.Reservoir_Offer (Items, Seen, 42, R, Err);
```

### `Reservoir_Skip_Start`

**In plain words:** Starts the fast reservoir method (Algorithm L). It gives the first weight.

**Ada call** (package `Ricemath_Sampling.Subset`):

```ada
function Reservoir_Skip_Start (K : U64; R : in out U.Random_Source'Class) return Weight_Result;
```

**Inputs:**

- `K` (a count): the size of the reservoir. Allowed: 1 or more.
- `R`: the random source.

**Units:** `K` is a count. The result has no unit.

**Result:** `Value` is the start weight, between 0 and 1.

**It fails when:** `K` is 0 (`invalid input`). No draw is made.

**Example:**

```ada
W0 : constant Sub.Weight_Result := Sub.Reservoir_Skip_Start (10, R);
```

### `Reservoir_Skip_Next`

**In plain words:** Tells you how many items to skip, and which place the next kept item takes (Algorithm L).

**Ada call** (package `Ricemath_Sampling.Subset`):

```ada
procedure Reservoir_Skip_Next (K : U64; W : in out Real; R : in out U.Random_Source'Class; Skip : out U64; Slot : out U64; Err : out Error);
```

**Inputs:**

- `K` (a count): the size of the reservoir. Allowed: 1 or more.
- `W` (no unit): the weight from `Reservoir_Skip_Start`. It changes. Allowed: finite, above 0 and below 1.
- `R`: the random source.

**Units:** `Skip` counts items. `Slot` is an index. `W` has no unit.

**Result:** `Skip` items to skip, and `Slot`, the place to replace.

**It fails when:** `K` is 0 or `W` is not valid (`invalid input`). A step has no value (`no value`) or does not end (`no convergence`). `W` then stays as it was.

**Example:**

```ada
Sub.Reservoir_Skip_Next (10, W, R, Skip, Slot, Err);
```

### `Weighted_Reservoir_Offer`

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

**Ada call** (package `Ricemath_Sampling.Weighted_Reservoir`):

```ada
procedure Weighted_Reservoir_Offer (Items : in out Item_Array; Keys : in out Real_Array; Len : in out Natural; Item : Unsigned_64; Weight : Real; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `keys` (a list that you own): same length as `items`.
- `len` (a count): how many places are in use. Start at 0. Allowed: not above the length of `items`.
- `item` (a whole number): the new item.
- `weight` (no unit): how much the item counts. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Weights share one unit. Keys have the inverse unit of the weight.

**Result:** Nothing. The lists and `len` change in place.

**It fails when:** `items` is empty, `keys` has a different length, `len` is too large, or `weight` is not finite or is below 0.

**Example:**

```ada
Items : W.Item_Array (0 .. 9) := [others => 0];
Keys  : W.Real_Array (0 .. 9) := [others => 0.0];
Len   : Natural := 0;
Err   : Error;
...
W.Weighted_Reservoir_Offer (Items, Keys, Len, 42, 2.5, R, Err);
```

## Space-filling sample points

### `Stratified`

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Ada call** (package `Ricemath_Sampling.Stratified`):

```ada
procedure Stratified (Out_Values : in out Real_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `out` (a list that you own): its length is the number of parts. Allowed: from 1 to below 2^32.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Dimensionless, in [0, 1).

**Result:** The list `out` holds one point in each part, in order: part 0 first.

**It fails when:** The length of `out` is 0 or 2^32 or more.

**Example:**

```ada
Points : Str.Real_Array (0 .. 3);
Err    : Error;
...
Str.Stratified (Points, R, Err);
```

### `Latin_Hypercube`

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Ada call** (package `Ricemath_Sampling.Stratified`):

```ada
procedure Latin_Hypercube (N : Unsigned_64; Out_Values : in out Real_Array; Perm : in out U32_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `n` (a count): the number of points. Allowed: from 1 to below 2^32.
- `out` (a list that you own): the points. Its length is a multiple of `n`, at least `n`.
- `perm` (a list that you own): work space with `n` places.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Units:** Dimensionless, in [0, 1).

**Result:** The list `out` holds the points. Each dimension has one point in each of `n` equal parts.

**It fails when:** `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`.

**Example:**

```ada
Cube : Str.Real_Array (0 .. 5);   --  3 points, 2 coordinates
Perm : Str.U32_Array (0 .. 2);
Err  : Error;
...
Str.Latin_Hypercube (3, Cube, Perm, R, Err);
```

### `Latin_Hypercube_Centered`

**In plain words:** Like `Latin_Hypercube`, but each point is in the middle of its stratum. It uses no uniform draw.

**Ada call** (package `Ricemath_Sampling.Stratified`):

```ada
procedure Latin_Hypercube_Centered (N : Unsigned_64; Out_Values : in out Real_Array; Perm : in out U32_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

As for `Latin_Hypercube`.

**Units:** Dimensionless, in (0, 1).

**Result:** As for `Latin_Hypercube`.

**It fails when:** The same errors as `Latin_Hypercube`.

**Example:**

```ada
Str.Latin_Hypercube_Centered (3, Cube, Perm, R, Err);
```

### `Latin_Hypercube_Centred`

**In plain words:** The old spelling of `Latin_Hypercube_Centered`. It is deprecated. Use the new name.

**Ada call** (package `Ricemath_Sampling.Stratified`):

```ada
procedure Latin_Hypercube_Centred (N : Unsigned_64; Out_Values : in out Real_Array; Perm : in out U32_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

As for `Latin_Hypercube`.

**Units:** Dimensionless, in (0, 1).

**Result:** As for `Latin_Hypercube`.

**It fails when:** The same errors as `Latin_Hypercube`.

**Example:**

```ada
Str.Latin_Hypercube_Centred (3, Cube, Perm, R, Err);
```

### `Jittered_Grid`

**In plain words:** Puts one random point in each cell of a regular grid with `K` cells on each axis.

**Ada call** (package `Ricemath_Sampling.Stratified`):

```ada
procedure Jittered_Grid (K : Unsigned_32; D : Natural; Out_Values : in out Real_Array; R : in out U.Random_Source'Class; Err : out Error);
```

**Inputs:**

- `K` (a count): the cells on each axis. Allowed: 1 or more.
- `D` (a count): the number of axes. Allowed: 1 or more, and K to the power D below 2 to the power 32.
- `Out_Values`: your list. Its length is K to the power D, times D.
- `R`: the random source.

**Units:** Dimensionless, in [0, 1).

**Result:** Nothing. `Out_Values` is set, last coordinate first to change.

**It fails when:** `K` or `D` is 0, the grid is too big, or `Out_Values` has the wrong length (`invalid input`).

**Example:**

```ada
Grid : Str.Real_Array (0 .. 7);   --  k = 2, d = 2: 4 cells, 8 values
Err  : Error;
...
Str.Jittered_Grid (2, 2, Grid, R, Err);
```

## Example program

The files `ada/examples/sampling_example.ads`, `ada/examples/sampling_example.adb` and `ada/examples/run_example.adb` hold a complete program. It uses four functions and shows one error. The source in this example is a plain counter. Use it for the demonstration only. A test of the repository keeps the code and the output below equal to the program.

<!-- ada-example-code -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Interfaces;
with Ricemath_Sampling;
with Ricemath_Sampling.Inversion;
with Ricemath_Sampling.Normal;
with Ricemath_Sampling.Stratified;
with Ricemath_Sampling.Uniform;

package body Sampling_Example is
   use type Interfaces.Unsigned_64;
   use type Ricemath_Sampling.Status_Kind;

   package U is new Ricemath_Sampling.Uniform (Long_Float);
   package I is new Ricemath_Sampling.Inversion (Long_Float, U);
   package N is new Ricemath_Sampling.Normal (Long_Float, U);
   package S is new Ricemath_Sampling.Stratified (Long_Float, U);

   --  A plain counter. It is enough for this demonstration only. Use a
   --  random source of good quality for real work.
   type Counter_Source is new U.Random_Source with record
      State : Interfaces.Unsigned_64 := 1;
   end record;

   overriding
   function Next_U64 (R : in out Counter_Source) return Interfaces.Unsigned_64
   is
   begin
      R.State := R.State + 16#9E37_79B9_7F4A_7C15#;
      return R.State;
   end Next_U64;

   function Image (X : Long_Float) return String is
      Buffer : String (1 .. 14);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Image;

   procedure Run (Put : not null access procedure (Line : String)) is
      Source : Counter_Source;
      Normal : N.Result;
      Expo   : I.Result;
      Points : S.Real_Array (0 .. 3) := [others => 0.0];
      Err    : Ricemath_Sampling.Error;
   begin
      Put ("uniform_open " & Image (U.Uniform_Open (16#4000_0000_0000_0000#)));

      Normal := N.Normal (10.0, 2.0, Source);
      Put ("normal " & Image (Normal.Value));

      S.Stratified (Points, Source, Err);
      for P of Points loop
         Put ("stratified " & Image (P));
      end loop;

      Expo := I.Exponential (-1.0, Source);
      Put
        ("invalid input: "
         & Boolean'Image (Expo.Err.Kind = Ricemath_Sampling.Invalid_Input));
      Put (Ricemath_Sampling.Display (Expo.Err));
   end Run;
end Sampling_Example;
```

Output:

<!-- ada-example-output -->
```text
uniform_open 0.250000
normal 13.175502
stratified 0.059017
stratified 0.463525
stratified 0.618034
stratified 0.772542
invalid input: TRUE
invalid input rate: must be finite and positive
```

## Not in this release

The batch kernels of the Rust crate are not in the Ada package. Use the [Rust page](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) or the [C page](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) for them.

## Release notes

- 0.1.1: the first Ada release. It has the sampling functions of the sections above, with checked inputs, for Float and Long_Float.

## Licence

MIT or Apache 2.0, at your option.

## Technical notes

To run the tests, run `tools/gate.sh` in the root of the clone. Its last line is `GATE GREEN`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
