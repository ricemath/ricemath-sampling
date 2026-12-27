# sampling, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. This page shows how to use the library from a Fortran program. You need a Fortran 2018 compiler (`gfortran`) and `fpm`. Your program calls the C library of this project through the module `ricemath_sampling`.

### Words to know

- **Random source:** the part that gives raw random bits. You supply it. A function that gives 64 random bits is called a callback.
- **Code:** a whole number that each function returns. 0 means success.
- **Module:** `ricemath_sampling` in `fortran/src/ricemath_sampling.f90`. It holds the interfaces, the error codes and the type of the error detail record.

## Install

1. Install `gfortran` and `fpm`. Check them with `gfortran --version` and `fpm --version`.
2. Build the C library from this repository: `cargo build --release -p ricemath-sampling-capi`. This makes `target/release/libricemath_sampling_capi.so`.
3. In the folder `fortran`, build and test with `fpm`. Set `LIBRARY_PATH` and `LD_LIBRARY_PATH` to `target/release` of the checkout, and use the flag `-ffree-line-length-none`:

```text
LIBRARY_PATH=../target/release LD_LIBRARY_PATH=../target/release fpm test --profile release --flag "-ffree-line-length-none"
```

4. To use the library in your own project, add the folder `fortran` as a dependency of your `fpm.toml`, or compile `fortran/src/ricemath_sampling.f90` with your program and link it with `-L target/release -lricemath_sampling_capi`.

## Quick start

This program draws one normal number with mean 10 and standard deviation 2. Then it asks for an exponential number with a rate of -1, which is not allowed, and shows the error.

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_sampling
  implicit none
  integer(c_int64_t), save :: state = 42_c_int64_t
  type(c_funptr) :: source
  real(c_double) :: x
  integer(c_int32_t) :: code

  source = c_funloc(next_bits)
  code = rm_sampling_normal(10.0_c_double, 2.0_c_double, source, c_null_ptr, x)
  if (code == 0) print '(a,f0.6)', 'normal sample: ', x
  code = rm_sampling_exponential(-1.0_c_double, source, c_null_ptr, x)
  print '(a,i0,2a)', 'code ', code, ' = ', rm_sampling_kind_name(code)

contains

  !> A small random source (SplitMix64). Use your own good source in real work.
  function next_bits(ctx) bind(C) result(z)
    type(c_ptr), value :: ctx
    integer(c_int64_t) :: z
    if (.false.) print *, c_associated(ctx)
    state = state + int(z'9e3779b97f4a7c15', c_int64_t)
    z = state
    z = ieor(z, ishft(z, -30)) * int(z'bf58476d1ce4e5b9', c_int64_t)
    z = ieor(z, ishft(z, -27)) * int(z'94d049bb133111eb', c_int64_t)
    z = ieor(z, ishft(z, -31))
  end function next_bits
end program example
```

The output of this program is:

```text
normal sample: 12.068091
code 257 = invalid_input
```

## How to call a function

- The Fortran name is `rm_sampling_` and the name of the function. For single precision add `_f32` and use `real(c_float)`.
- Types: `double` is `real(c_double)`, `float` is `real(c_float)`, `uint64_t` is `integer(c_int64_t)` (same bits), `int32_t` is `integer(c_int32_t)`, `size_t` is `integer(c_size_t)`. A list is passed as an array, with its length as the next argument.
- Each function returns a code. The last argument, the error detail record of type `rm_sampling_error_detail`, is optional.
- A random source is `c_funloc` of a function with `bind(C)` that takes `type(c_ptr), value :: ctx` and returns `integer(c_int64_t)`. The `ctx` argument is passed back to it as it is. Use `c_null_ptr` when you need none.
- An error in your callback must not cross the C call: do not stop the program in it, and give it no error exit.

## Functions

Each section shows the Fortran function and the plain words of the function. The inputs are those of the library; the function takes them in the order of the module.

### `alias_build`

**Fortran function:** `rm_sampling_alias_build` (single precision: `rm_sampling_alias_build_f32` where the module has it).

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Inputs:**

- `weights` (whole numbers, no unit): the weight of each item. Allowed: not empty, fewer than 2^32 items, sum from 1 to below 2^64.
- `threshold`, `alias`, `work` (lists that you own): space for the table. Each must have one place for each weight.

**Result:** The sum of the weights. The table is in `threshold` and `alias`.

**It fails when:** The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length.

**Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

### `alias_sample`

**Fortran function:** `rm_sampling_alias_sample` (single precision: `rm_sampling_alias_sample_f32` where the module has it).

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Inputs:**

- `threshold` and `alias` (the table from `alias_build`): not empty, same length.
- `total` (whole number): the sum from `alias_build`. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The number of the chosen item, from 0.

**It fails when:** The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad.

**Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

### `bernoulli`

**Fortran function:** `rm_sampling_bernoulli` (single precision: `rm_sampling_bernoulli_f32` where the module has it).

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Inputs:**

- `p` (chance, no unit): the chance of true. Allowed: finite, from 0 to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false.

**It fails when:** `p` is not finite or is outside 0 to 1.

**Method:** Compares random bits with the exact binary value of `p`.

### `bernoulli_ratio`

**Fortran function:** `rm_sampling_bernoulli_ratio` (single precision: `rm_sampling_bernoulli_ratio_f32` where the module has it).

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Inputs:**

- `numerator` (whole number): the top of the fraction. Allowed: 0 up to the denominator.
- `denominator` (whole number): the bottom. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false. The chance of true is exactly numerator divided by denominator.

**It fails when:** The denominator is 0, or the numerator is above the denominator.

**Method:** Picks a whole number below the denominator and tests if it is below the numerator.

### `geometric`

**Fortran function:** `rm_sampling_geometric` (single precision: `rm_sampling_geometric_f32` where the module has it).

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Inputs:**

- `p` (chance, no unit): the chance of success in one try. Allowed: finite, above 0, up to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number, 0 or more.

**It fails when:** `p` is not finite, is 0 or is above 1. Or the random source is bad.

**Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

### `beta`

**Fortran function:** `rm_sampling_beta` (single precision: `rm_sampling_beta_f32` where the module has it).

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Inputs:**

- `a` (no unit): the first shape. Allowed: finite and above 0.
- `b` (no unit): the second shape. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws two gamma numbers and divides the first by their sum.

### `chi_squared`

**Fortran function:** `rm_sampling_chi_squared` (single precision: `rm_sampling_chi_squared_f32` where the module has it).

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): how many squares. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws a gamma number and doubles it.

### `gamma`

**Fortran function:** `rm_sampling_gamma` (single precision: `rm_sampling_gamma_f32` where the module has it).

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Inputs:**

- `shape` (no unit): how many events, can be a fraction. Allowed: finite and above 0.
- `scale` (unit of the result): the time for one event. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

### `student_t`

**Fortran function:** `rm_sampling_student_t` (single precision: `rm_sampling_student_t_f32` where the module has it).

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): a low value gives heavier tails. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Divides a normal number by the square root of a scaled chi-squared number.

### `cauchy`

**Fortran function:** `rm_sampling_cauchy` (single precision: `rm_sampling_cauchy_f32` where the module has it).

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number. The average of many results does not settle.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `von_mises`

**Fortran function:** `rm_sampling_von_mises` (single precision: `rm_sampling_von_mises_f32`).

**In plain words:** Gives you a random direction on a circle, as an angle in radians. Most directions fall near a location you choose; a concentration sets how close.

**Inputs:**

- `location` (radians): the most likely angle. Allowed: any finite number.
- `concentration` (no unit): how tight the angles are. Allowed: from 0 to 1e15. 0 gives an angle with no preferred side.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** An angle in radians, above -pi and at most pi.

**It fails when:** `location` is not finite, or `concentration` is below 0, not finite or above 1e15. The function returns the code `invalid_input`, and `out` keeps its value. The `detail` argument names the input.

**Example:**

```fortran
code = rm_sampling_von_mises(0.0_c_double, 2.0_c_double, source, c_null_ptr, x)
print '(a,l1)', 'in range: ', code == 0 .and. x > -3.2_c_double .and. x <= 3.2_c_double
```

Output:

```text
in range: T
```

### `exponential`

**Fortran function:** `rm_sampling_exponential` (single precision: `rm_sampling_exponential_f32` where the module has it).

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Inputs:**

- `rate` (events per unit of time): how often events come. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A time above 0. Its average is 1 divided by the rate.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

### `gumbel`

**Fortran function:** `rm_sampling_gumbel` (single precision: `rm_sampling_gumbel_f32` where the module has it).

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Inputs:**

- `location` (any unit): the most likely value. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `logistic`

**Fortran function:** `rm_sampling_logistic` (single precision: `rm_sampling_logistic_f32` where the module has it).

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `pareto`

**Fortran function:** `rm_sampling_pareto` (single precision: `rm_sampling_pareto_f32` where the module has it).

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Inputs:**

- `shape` (no unit): a higher value makes huge sizes rarer. Allowed: finite and above 0.
- `scale` (same unit as the result): the smallest possible size. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number at or above the scale.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

### `weibull`

**Fortran function:** `rm_sampling_weibull` (single precision: `rm_sampling_weibull_f32` where the module has it).

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Inputs:**

- `shape` (no unit): below 1 means early failures, above 1 means wear out. Allowed: finite and above 0.
- `scale` (same unit as the result): a typical lifetime. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A lifetime above 0.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

### `normal`

**Fortran function:** `rm_sampling_normal` (single precision: `rm_sampling_normal_f32` where the module has it).

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Inputs:**

- `mean` (any unit): the centre. Allowed: any finite number.
- `standard_deviation` (same unit): the spread. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large, or the random source is bad.

**Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

### `normal_tail`

**Fortran function:** `rm_sampling_normal_tail` (single precision: `rm_sampling_normal_tail_f32` where the module has it).

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Inputs:**

- `a` (same unit as the result, in standard deviations): the limit. Allowed: finite, from 0 to 2^32.

**Result:** A number at or above `a`.

**It fails when:** `a` is not finite, is below 0 or is above 2^32. Or the random source is bad.

**Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

### `cholesky_lower`

**Fortran function:** `rm_sampling_cholesky_lower` (single precision: `rm_sampling_cholesky_lower_f32`).

**In plain words:** Takes a covariance matrix (how several numbers vary and move together) and gives you its lower-triangle factor. You pass the factor to [multivariate_normal](#multivariate_normal). It draws no random number.

**Call:** `code = rm_sampling_cholesky_lower(covariance, covariance_len, n, lower, lower_len [, detail])`. `covariance` and `lower` are `real(c_double)` arrays. `covariance_len`, `n` and `lower_len` are `integer(c_size_t)`.

**Inputs:**

- `covariance` (unit squared): an `n` by `n` matrix, row by row. Allowed: finite, exactly symmetric, positive definite.
- `n` (no unit): the number of rows. Allowed: 1 or more.
- `lower`: your space for the result, with `n * n` entries.

**Result:** The factor `L` with `L L^T = covariance`, in the unit of the deviation. The part above the diagonal is 0.

**It fails when:** `n` is 0, a list has the wrong length, or `covariance` is not finite, not symmetric or not positive definite. The function returns the code `invalid_input`.

**Method:** Cholesky factorisation, row by row.

### `multivariate_normal`

**Fortran function:** `rm_sampling_multivariate_normal` (single precision: `rm_sampling_multivariate_normal_f32`).

**In plain words:** Gives you one random point of several numbers that vary together, with the means and the spread that you choose. Use it for linked measurements.

**Call:** `code = rm_sampling_multivariate_normal(mean, mean_len, lower, lower_len, out, out_len, source, ctx [, detail])`. `mean`, `lower` and `out` are `real(c_double)` arrays. The lengths are `integer(c_size_t)`. `source` is a `type(c_funptr)`. `ctx` is a `type(c_ptr)`.

**Inputs:**

- `mean` (any unit): the centres. Allowed: not empty, finite.
- `lower` (unit of the deviation): the factor from [cholesky_lower](#cholesky_lower). Allowed: `n * n` finite entries, diagonal above 0.
- `out`: your space for the result, with the length of `mean`.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** `mean + L z`, in the unit of `mean`.

**It fails when:** an input is outside its range (no number is drawn), or a result is not finite.

**Method:** Draws one standard normal number for each entry in index order, then applies the factor.

### `unit_sphere`

**Fortran function:** `rm_sampling_unit_sphere` (single precision: `rm_sampling_unit_sphere_f32`).

**In plain words:** Gives you a random direction: a point on the surface of a sphere with radius 1, in as many dimensions as the length of your list.

**Call:** `code = rm_sampling_unit_sphere(out, out_len, source, ctx [, detail])`. `out` is a `real(c_double)` array and `out_len` is `integer(c_size_t)`.

**Inputs:**

- `out`: your space for the result. Its length is the number of dimensions. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Numbers without a unit; their squares add up to 1.

**It fails when:** `out` is empty (no number is drawn), or every try gives a zero norm.

**Method:** Draws a standard normal number for each entry and divides by the norm.

### `unit_ball`

**Fortran function:** `rm_sampling_unit_ball` (single precision: `rm_sampling_unit_ball_f32`).

**In plain words:** Gives you a random point inside a ball with radius 1, in as many dimensions as the length of your list, spread evenly through the volume.

**Call:** `code = rm_sampling_unit_ball(out, out_len, source, ctx [, detail])`. The types are the same as for `unit_sphere`.

**Inputs:**

- `out`: your space for the result. Its length is the number of dimensions. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Numbers without a unit; their squares add up to 1 or less.

**It fails when:** the same as [unit_sphere](#unit_sphere).

**Method:** Draws a point of [unit_sphere](#unit_sphere), then one more word to scale it by `exp(ln(u) / d)`.

**Example (for the four functions above):**

```fortran
real(c_double) :: cov(4), lower(4), mean(2), p(2), s(3)
mean = [1.0_c_double, 2.0_c_double]
cov = [4.0_c_double, 2.0_c_double, 2.0_c_double, 5.0_c_double]
code = rm_sampling_cholesky_lower(cov, 4_c_size_t, 2_c_size_t, lower, 4_c_size_t)
print '(a,l1)', 'factor: ', code == 0 .and. all(abs(lower - [2.0_c_double, 0.0_c_double, 1.0_c_double, 2.0_c_double]) < 1e-12_c_double)
code = rm_sampling_multivariate_normal(mean, 2_c_size_t, lower, 4_c_size_t, p, 2_c_size_t, source, c_null_ptr)
print '(a,l1)', 'point: ', code == 0
code = rm_sampling_unit_sphere(s, 3_c_size_t, source, c_null_ptr)
print '(a,l1)', 'on sphere: ', code == 0 .and. abs(sum(s * s) - 1.0_c_double) < 1e-12_c_double
code = rm_sampling_unit_ball(s, 3_c_size_t, source, c_null_ptr)
print '(a,l1)', 'in ball: ', code == 0 .and. sum(s * s) <= 1.0_c_double + 1e-12_c_double
code = rm_sampling_cholesky_lower([1.0_c_double, 2.0_c_double, 2.0_c_double, 1.0_c_double], 4_c_size_t, 2_c_size_t, lower, 4_c_size_t)
print '(a,l1)', 'not positive definite: ', iand(code, 255_c_int32_t) == RM_SAMPLING_INVALID_INPUT
```

Output:

```text
factor: T
point: T
on sphere: T
in ball: T
not positive definite: T
```

### `standard_normal`

**Fortran function:** `rm_sampling_standard_normal` (single precision: `rm_sampling_standard_normal_f32` where the module has it).

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number. Most results are between -3 and 3.

**It fails when:** The random source is bad.

**Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.

### `latin_hypercube`

**Fortran function:** `rm_sampling_latin_hypercube` (single precision: `rm_sampling_latin_hypercube_f32` where the module has it).

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Inputs:**

- `n` (a count): the number of points. Allowed: from 1 to below 2^32.
- `out` (a list that you own): the points. Its length is a multiple of `n`, at least `n`.
- `perm` (a list that you own): work space with `n` places.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds the points. Each dimension has one point in each of `n` equal parts.

**It fails when:** `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`.

**Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

### `stratified`

**Fortran function:** `rm_sampling_stratified` (single precision: `rm_sampling_stratified_f32` where the module has it).

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Inputs:**

- `out` (a list that you own): its length is the number of parts. Allowed: from 1 to below 2^32.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds one point in each part, in order: part 0 first.

**It fails when:** The length of `out` is 0 or 2^32 or more.

**Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

### `choose_sorted`

**Fortran function:** `rm_sampling_choose_sorted` (single precision: `rm_sampling_choose_sorted_f32` where the module has it).

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Inputs:**

- `n` (a count): the size of the population. Allowed: at least the length of `out`.
- `out` (a list that you own): its length is k, the count to pick.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds k different numbers in increasing order.

**It fails when:** The length of `out` is above `n`, or the random source is bad.

**Method:** Floyd method: it gives each group of k the same chance.

### `reservoir_offer`

**Fortran function:** `rm_sampling_reservoir_offer` (single precision: `rm_sampling_reservoir_offer_f32` where the module has it).

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `seen` (a count): how many items you offered before. Start at 0. Allowed: below the largest 64-bit number.
- `item` (a whole number): the new item.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. `items` and `seen` change in place.

**It fails when:** `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad.

**Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

### `shuffle`

**Fortran function:** `rm_sampling_shuffle_u64` (single precision: `rm_sampling_shuffle_u64_f32` where the module has it).

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Inputs:**

- `items` (a list that you own): the list to mix. Any length that fits in a 64-bit count.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. The list is changed in place. Each order has the same chance.

**It fails when:** The list length does not fit in a 64-bit count, or the random source is bad.

**Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

### `uniform_below`

**Fortran function:** `rm_sampling_uniform_below` (single precision: `rm_sampling_uniform_below_f32` where the module has it).

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Inputs:**

- `n` (a count, whole number): how many values to pick from. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number from 0 to n minus 1. Each value has the same chance.

**It fails when:** `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value).

**Method:** Throws away bits that would favour some values, so the result has no bias.

### `uniform_fine`

**Fortran function:** `rm_sampling_uniform_fine` (single precision: `rm_sampling_uniform_fine_f32` where the module has it).

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0 and below 1. Very small values occur with the right chance.

**It fails when:** It never fails.

**Method:** Draws bits again to add detail, so tiny values keep their true chance.

### `uniform_open`

**Fortran function:** `rm_sampling_uniform_open` (single precision: `rm_sampling_uniform_open_f32` where the module has it).

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Inputs:**

- `bits` (64 random bits, any value): the random bits to turn into a number.

**Result:** A number strictly between 0 and 1.

**It fails when:** It never fails.

**Method:** Turns the bits into a fraction with exact spacing.

### `weighted_reservoir_offer`

**Fortran function:** `rm_sampling_weighted_reservoir_offer` (single precision: `rm_sampling_weighted_reservoir_offer_f32` where the module has it).

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `keys` (a list that you own): same length as `items`.
- `len` (a count): how many places are in use. Start at 0. Allowed: not above the length of `items`.
- `item` (a whole number): the new item.
- `weight` (no unit): how much the item counts. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. The lists and `len` change in place.

**It fails when:** `items` is empty, `keys` has a different length, `len` is too large, or `weight` is not finite or is below 0.

**Method:** Gives each item a random key from its weight and keeps the items with the best keys.

Not in this language: `uniform_open_batch`, `stratified_batch`, `batch_kernel`.

## Errors

Each function returns a code. 0 means success. Any other value is an error, and the program goes on: the library does not stop it. A code is a kind (1 to 6), plus 256 times the position of the bad argument plus 1. In the example, code 257 is kind 1 (`RM_SAMPLING_INVALID_INPUT`) at argument 1.

| Kind | Name in the module | Meaning |
|---|---|---|
| 1 | `RM_SAMPLING_INVALID_INPUT` | An argument is not allowed. Correct it. |
| 2 | `RM_SAMPLING_NO_VALUE` | The result has no finite value that the number type can hold. Use smaller inputs. |
| 3 | `RM_SAMPLING_NO_CONVERGENCE` | A loop reached its round limit. A random source that repeats one value causes this. |
| 4 | `RM_SAMPLING_NULL_POINTER` | A pointer argument was null. |
| 5 | `RM_SAMPLING_PANIC` | The library met an internal fault. |
| 6 | `RM_SAMPLING_UNKNOWN_ERROR` | Any other fault. |

Call `rm_sampling_kind_name(code)` to get the name of the kind as text. Pass a variable of type `rm_sampling_error_detail` as the last argument to get the argument name in `field` and the reason in `reason`.

## Number types

- `real(c_double)` is a 64-bit float. `real(c_float)` is a 32-bit float. The `_f32` functions use `real(c_float)`.
- Counts and indices are 64-bit whole numbers (`integer(c_int64_t)`, the same bits as `uint64_t`). They have no unit.
- The quality of your random source sets the quality of the samples.

## Accuracy

The tests of this folder call the C functions from Fortran and compare each code and each result with the reference rows of the library, with the bound of each row.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md).

### Unreleased

- First user page for Fortran.

## Source

The source folder is [fortran](https://github.com/ricemath/ricemath-sampling/tree/main/fortran).

## Help

Write to the issue tracker of [the repository](https://github.com/ricemath/ricemath-sampling/issues).

## Technical notes

The tests of the folder run in the gate.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
