# ricemath-sampling, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sampling/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sampling/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sampling/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sampling/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns. People use it for games, simulations, tests and experiments. For example, you can make 1,000 random heights of adults to test a program. The numbers are exact, and the library never fails without telling you.

## Install

Build the C library from a checkout of this repository.
Use Rust 1.85 or later to build it and a C99 compiler for your program.
The header also works in C++. The host build gives static and shared libraries.
The commands below target Linux. Firmware builds need the matching Rust target.

```sh
cargo build --release -p ricemath-sampling-capi
cc -std=c99 -I capi/include prog.c target/release/libricemath_sampling_capi.a -ldl -lpthread -lm -o prog
./prog
```

Include the declarations with `#include "ricemath_sampling.h"`.
For a shared library, use these Linux commands:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_sampling_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself `libricemath_sampling_capi.so` (on macOS, `@rpath/libricemath_sampling_capi.dylib`), so a program finds it through the standard folders or through an rpath set at link time, not through the build folder. Copy it next to your program or into a folder on the library path.

## Prebuilt archives

Prebuilt archives are on the release page:
https://github.com/ricemath/ricemath-sampling/releases

Each archive is named `ricemath-sampling-capi-<version>-<target>.tar.gz`.
On Windows, the archive is `ricemath-sampling-capi-<version>-<target>.zip`.
Each archive has the header, the shared library, the static library and the licence files.

These archives are available. The normal archive is the first row. Use it unless you know your processor level:

| Archive | Target | Processor level | Use |
| --- | --- | --- | --- |
| `ricemath-sampling-capi-<version>-x86_64-unknown-linux-gnu` | `x86_64-unknown-linux-gnu` | baseline | Normal, recommended |
| `ricemath-sampling-capi-<version>-aarch64-unknown-linux-gnu` | `aarch64-unknown-linux-gnu` | baseline | Normal, recommended |
| `ricemath-sampling-capi-<version>-x86_64-apple-darwin` | `x86_64-apple-darwin` | baseline | Normal, recommended |
| `ricemath-sampling-capi-<version>-aarch64-apple-darwin` | `aarch64-apple-darwin` | baseline | Normal, recommended |
| `ricemath-sampling-capi-<version>-x86_64-pc-windows-msvc` | `x86_64-pc-windows-msvc` | baseline | Normal, recommended |
| `ricemath-sampling-capi-<version>-aarch64-pc-windows-msvc` | `aarch64-pc-windows-msvc` | baseline | Normal, recommended |
| `ricemath-sampling-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | `x86_64-unknown-linux-gnu` | x86-64-v3 | Processors with AVX2 |
| `ricemath-sampling-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | `x86_64-unknown-linux-gnu` | x86-64-v4 | Processors with AVX-512 |
| `ricemath-sampling-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | `x86_64-pc-windows-msvc` | x86-64-v3 | Processors with AVX2 |
| `ricemath-sampling-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | `x86_64-pc-windows-msvc` | x86-64-v4 | Processors with AVX-512 |

The level builds do not use fused multiply-add, so each result has the same bits as the baseline.
Each level build is replayed against the baseline results before the archive is packed.
If the build machine has no AVX-512, the x86-64-v4 archive is built and not run. The release text then says `built and not run`.

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end shows the levels, for example `x86-64-v3 (supported, searched)`.
A program stops on a processor below the level of its archive.

Each release has a file named `SHA256SUMS.txt`.
Put the archives and this file in one folder.
Then verify the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Quick start

Save this complete program as `prog.c` and use the commands above.
It converts a fixed word to a fraction. Applications supply their own random words.

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
int main(void) {
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_uniform_open(UINT64_C(0x8000000000000000), &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=0.50000000000000011
```

This complete program shows an input error:

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    double out = 0;
    rm_sampling_error_detail detail;
    int32_t status = rm_sampling_exponential(-1, next_word, &index, &out, &detail);
    printf("%" PRId32 " %s %s %s\n", status,
           rm_sampling_error_kind_name(status), detail.field, detail.reason);
    return 0;
}
```

```text
257 invalid_input rate must be finite and positive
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

Each declaration below comes from the public header. A `_f32` declaration uses
`float` instead of `double`. Integer-only functions have one declaration.
Each array stays in memory that you own. The library does not keep your pointers.
All pointers must be aligned, valid for their declared lengths and disjoint from mutable arguments.
Every pointer and callback is required, even for an empty array, except for `ctx` and `detail`.
`ctx` can be null if your callback accepts it. `detail` can always be null.
The library writes scalar outputs only on success. Arrays can change before an error.

`next_u64(ctx)` must return 64 uniform random bits each time. Use a tested random source.
The fixed-word callback in these examples only makes the printed results repeatable.
The library stores no state. Concurrent calls need separate source state, buffers and details.
A callback must return normally across the C boundary.

[standard_normal](#standard_normal) | [normal](#normal) | [normal_tail](#normal_tail) | [exponential](#exponential) | [weibull](#weibull) | [gumbel](#gumbel) | [logistic](#logistic) | [cauchy](#cauchy) | [pareto](#pareto) | [gamma](#gamma) | [beta](#beta) | [chi_squared](#chi_squared) | [student_t](#student_t) | [uniform_fine](#uniform_fine) | [uniform_open](#uniform_open) | [bernoulli](#bernoulli) | [geometric](#geometric) | [bernoulli_ratio](#bernoulli_ratio) | [uniform_below](#uniform_below) | [shuffle](#shuffle) | [choose_sorted](#choose_sorted) | [reservoir_offer](#reservoir_offer) | [weighted_reservoir_offer](#weighted_reservoir_offer) | [alias_build](#alias_build) | [alias_sample](#alias_sample) | [stratified](#stratified) | [latin_hypercube](#latin_hypercube) | [alias_weights_from_float](#alias_weights_from_float) | [alias_build_float](#alias_build_float) | [poisson](#poisson) | [binomial](#binomial) | [hypergeometric](#hypergeometric) | [multinomial](#multinomial) | [dirichlet](#dirichlet) | [fisher_f](#fisher_f) | [normal_truncated](#normal_truncated) | [normal_between](#normal_between) | [cholesky_lower](#cholesky_lower) | [multivariate_normal](#multivariate_normal) | [unit_sphere](#unit_sphere) | [unit_ball](#unit_ball) | [latin_hypercube_centered](#latin_hypercube_centered) | [jittered_grid](#jittered_grid) | [reservoir_skip_start](#reservoir_skip_start) | [reservoir_skip_next](#reservoir_skip_next) | [von_mises](#von_mises)

[rm_sampling_error_kind](#rm_sampling_error_kind) | [rm_sampling_error_kind_name](#rm_sampling_error_kind_name) | [rm_sampling_version](#rm_sampling_version) | [rm_sampling_latin_hypercube_centred](#rm_sampling_latin_hypercube_centred)

### `standard_normal`

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Call:**

```c
int32_t rm_sampling_standard_normal(rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_standard_normal_f32(rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A finite number. Most results are between -3 and 3. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_standard_normal(next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=1.6004459762362668
```

**Method:** Uses a 256-layer ziggurat with an exact rejection step for the far tail.

### `normal`

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Call:**

```c
int32_t rm_sampling_normal(double mean, double standard_deviation, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_normal_f32(float mean, float standard_deviation, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `double` | result unit | (any unit): the centre. | any finite number. |
| `standard_deviation` | `double` | result unit | (same unit): the spread. | finite and 0 or more. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | result unit | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A finite number. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_normal(12, 2, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=15.200891952472533
```

**Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

### `normal_tail`

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Call:**

```c
int32_t rm_sampling_normal_tail(double a, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_normal_tail_f32(float a, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` | none | (same unit as the result, in standard deviations): the limit. | finite, from 0 to 2^32. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A number at or above `a`. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_normal_tail(2, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=2.0559167076527474
```

**Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

### `exponential`

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Call:**

```c
int32_t rm_sampling_exponential(double rate, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_exponential_f32(float rate, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `double` | inverse time | (events per unit of time): how often events come. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | result unit | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A nonnegative time. Its average is 1 divided by the rate. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_exponential(2, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=0.46402251474585177
```

**Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

### `weibull`

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Call:**

```c
int32_t rm_sampling_weibull(double shape, double scale, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_weibull_f32(float shape, float scale, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | `double` | none | (no unit): below 1 means early failures, above 1 means wear out. | finite and above 0. |
| `scale` | `double` | result unit | (same unit as the result): a typical lifetime. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | result unit | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A nonnegative lifetime. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_weibull(2, 3, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=2.890052813604854
```

**Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

### `gumbel`

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Call:**

```c
int32_t rm_sampling_gumbel(double location, double scale, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_gumbel_f32(float location, float scale, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | `double` | result unit | (any unit): the most likely value. | any finite number. |
| `scale` | `double` | result unit | (same unit): the spread. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | result unit | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. Any finite number. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_gumbel(10, 3, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=12.061104768573566
```

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `logistic`

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Call:**

```c
int32_t rm_sampling_logistic(double location, double scale, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_logistic_f32(float location, float scale, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | `double` | result unit | (any unit): the centre. | any finite number. |
| `scale` | `double` | result unit | (same unit): the spread. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | result unit | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. Any finite number. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_logistic(10, 3, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=11.274938624975952
```

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `cauchy`

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Call:**

```c
int32_t rm_sampling_cauchy(double location, double scale, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_cauchy_f32(float location, float scale, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | `double` | result unit | (any unit): the centre. | any finite number. |
| `scale` | `double` | result unit | (same unit): the spread. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | result unit | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. Any finite number. The average of many results does not settle. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_cauchy(10, 3, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=11.02370018500182
```

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `pareto`

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Call:**

```c
int32_t rm_sampling_pareto(double shape, double scale, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_pareto_f32(float shape, float scale, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | `double` | none | (no unit): a higher value makes huge sizes rarer. | finite and above 0. |
| `scale` | `double` | result unit | (same unit as the result): the smallest possible size. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | result unit | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A number at or above the scale. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_pareto(2, 3, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=4.7713763364363659
```

**Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

### `gamma`

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Call:**

```c
int32_t rm_sampling_gamma(double shape, double scale, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_gamma_f32(float shape, float scale, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | `double` | none | (no unit): how many events, can be a fraction. | finite and above 0. |
| `scale` | `double` | result unit | (unit of the result): the time for one event. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | result unit | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A nonnegative number. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_gamma(2, 3, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=14.112750353751533
```

**Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

### `beta`

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Call:**

```c
int32_t rm_sampling_beta(double a, double b, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_beta_f32(float a, float b, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` | none | (no unit): the first shape. | finite and above 0. |
| `b` | `double` | none | (no unit): the second shape. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A number from 0 to 1. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_beta(2, 3, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=0.43034995870675402
```

**Method:** Draws two gamma numbers and divides the first by their sum.

### `chi_squared`

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Call:**

```c
int32_t rm_sampling_chi_squared(double degrees_of_freedom, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_chi_squared_f32(float degrees_of_freedom, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `degrees_of_freedom` | `double` | none | (a count, may be a fraction): how many squares. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A nonnegative number. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_chi_squared(8, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=15.328774881147503
```

**Method:** Draws a gamma number and doubles it.

### `student_t`

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Call:**

```c
int32_t rm_sampling_student_t(double degrees_of_freedom, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_student_t_f32(float degrees_of_freedom, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `degrees_of_freedom` | `double` | none | (a count, may be a fraction): a low value gives heavier tails. | finite and above 0. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A finite number. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_student_t(8, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=2.1304085001366171
```

**Method:** Divides a normal number by the square root of a scaled chi-squared number.

### `uniform_fine`

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Call:**

```c
int32_t rm_sampling_uniform_fine(rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_uniform_fine_f32(rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A number above 0 and below 1. Very small values occur with the right chance. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_uniform_fine(next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=0.87372039038604909
```

**Method:** Draws bits again to add detail, so tiny values keep their true chance.

### `uniform_open`

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Call:**

```c
int32_t rm_sampling_uniform_open(uint64_t bits, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_uniform_open_f32(uint64_t bits, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | `uint64_t` | none | (64 random bits, any value): the random bits to turn into a number. | See the stated range and function limits. |
| `out` | `double *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A number strictly between 0 and 1. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
int main(void) {
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_uniform_open(UINT64_C(0x8000000000000000), &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=0.50000000000000011
```

**Method:** Turns the bits into a fraction with exact spacing.

### `bernoulli`

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Call:**

```c
int32_t rm_sampling_bernoulli(double p, rm_sampling_next_u64 next_u64, void *ctx, int32_t *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_bernoulli_f32(float p, rm_sampling_next_u64 next_u64, void *ctx, int32_t *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | (chance, no unit): the chance of true. | finite, from 0 to 1. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `int32_t *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. true or false. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    int32_t out = 0;
    int32_t status = rm_sampling_bernoulli(0.4, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%" PRId32 "\n", out);
    return 0;
}
```

```text
status=0
out=0
```

**Method:** Compares random bits with the exact binary value of `p`.

### `geometric`

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Call:**

```c
int32_t rm_sampling_geometric(double p, rm_sampling_next_u64 next_u64, void *ctx, uint64_t *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_geometric_f32(float p, rm_sampling_next_u64 next_u64, void *ctx, uint64_t *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | (chance, no unit): the chance of success in one try. | finite, above 0, up to 1. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `uint64_t *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A whole number, 0 or more. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t out = 0;
    int32_t status = rm_sampling_geometric(0.4, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%" PRIu64 "\n", out);
    return 0;
}
```

```text
status=0
out=0
```

**Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

### `bernoulli_ratio`

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Call:**

```c
int32_t rm_sampling_bernoulli_ratio(uint64_t numerator, uint64_t denominator, rm_sampling_next_u64 next_u64, void *ctx, int32_t *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `numerator` | `uint64_t` | none | (whole number): the top of the fraction. | 0 up to the denominator. |
| `denominator` | `uint64_t` | none | (whole number): the bottom. | 1 or more. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `int32_t *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. true or false. The chance of true is exactly numerator divided by denominator. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    int32_t out = 0;
    int32_t status = rm_sampling_bernoulli_ratio(3, 7, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%" PRId32 "\n", out);
    return 0;
}
```

```text
status=0
out=0
```

**Method:** Picks a whole number below the denominator and tests if it is below the numerator.

### `uniform_below`

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Call:**

```c
int32_t rm_sampling_uniform_below(uint64_t n, rm_sampling_next_u64 next_u64, void *ctx, uint64_t *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | (a count, whole number): how many values to pick from. | 1 or more. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `uint64_t *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. A whole number from 0 to n minus 1. Each value has the same chance. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t out = 0;
    int32_t status = rm_sampling_uniform_below(10, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%" PRIu64 "\n", out);
    return 0;
}
```

```text
status=0
out=6
```

**Method:** Throws away bits that would favour some values, so the result has no bias.

### `shuffle`

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Call:**

```c
int32_t rm_sampling_shuffle_u64(uint64_t *items, size_t items_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | `uint64_t *` | none | (a list that you own): the list to mix. Any length that fits in a 64-bit count. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `items_len` | `size_t` | none | Number of elements available at `items`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. `items` keeps the same `uint64_t` identifiers, in a random order. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t items[] = {1, 2, 3};
    int32_t status = rm_sampling_shuffle_u64(items, sizeof items / sizeof items[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("items:");
    for (size_t i = 0; i < sizeof items / sizeof items[0]; ++i) {
        printf(" %" PRIu64 "", items[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
items: 1 3 2
```

**Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

### `choose_sorted`

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Call:**

```c
int32_t rm_sampling_choose_sorted(uint64_t n, uint64_t *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | (a count): the size of the population. | at least the length of `out`. |
| `out` | `uint64_t *` | none | (a list that you own): its length is k, the count to pick. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: out_len <= n. All counts fit uint64_t.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `out` holds `out_len` distinct `uint64_t` indices in increasing order. Each is below `n`. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t out[] = {0, 0, 0};
    int32_t status = rm_sampling_choose_sorted(10, out, sizeof out / sizeof out[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %" PRIu64 "", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 4 5 6
```

**Method:** Floyd method: it gives each group of k the same chance.

### `reservoir_offer`

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Call:**

```c
int32_t rm_sampling_reservoir_offer(uint64_t *items, size_t items_len, uint64_t *seen, uint64_t item, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | `uint64_t *` | none | (a list that you own): the sample. | not empty. Caller-owned memory; required, including at length 0. |
| `items_len` | `size_t` | none | Number of elements available at `items`; must match the buffer limits below. | See the stated range and function limits. |
| `seen` | `uint64_t *` | none | (a count): how many items you offered before. Start at 0. | below the largest 64-bit number. Caller-owned memory; required, including at length 0. |
| `item` | `uint64_t` | none | (a whole number): the new item. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: items_len > 0. Initialise *seen to 0 for a new stream. Before each call *seen < 2^64 - 1.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `items` holds the updated sample of `uint64_t` identifiers. `*seen` is incremented by one. Keep both between calls. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t items[] = {1, 2, 3};
    uint64_t seen = 2;
    int32_t status = rm_sampling_reservoir_offer(items, sizeof items / sizeof items[0], &seen, 7, next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("items:");
    for (size_t i = 0; i < sizeof items / sizeof items[0]; ++i) {
        printf(" %" PRIu64 "", items[i]);
    }
    putchar('\n');
    printf("seen=%" PRIu64 "\n", seen);
    return 0;
}
```

```text
status=0
items: 1 2 7
seen=3
```

**Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

### `weighted_reservoir_offer`

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

**Call:**

```c
int32_t rm_sampling_weighted_reservoir_offer(uint64_t *items, size_t items_len, double *keys, size_t keys_len, size_t *len, uint64_t item, double weight, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_weighted_reservoir_offer_f32(uint64_t *items, size_t items_len, float *keys, size_t keys_len, size_t *len, uint64_t item, float weight, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | `uint64_t *` | none | (a list that you own): the sample. | not empty. Caller-owned memory; required, including at length 0. |
| `items_len` | `size_t` | none | Number of elements available at `items`; must match the buffer limits below. | See the stated range and function limits. |
| `keys` | `double *` | none | (a list that you own): same length as `items`. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `keys_len` | `size_t` | none | Number of elements available at `keys`; must match the buffer limits below. | See the stated range and function limits. |
| `len` | `size_t *` | none | (a count): how many places are in use. Start at 0. | not above the length of `items`. Caller-owned memory; required, including at length 0. |
| `item` | `uint64_t` | none | (a whole number): the new item. | See the stated range and function limits. |
| `weight` | `double` | none | (no unit): how much the item counts. | finite and 0 or more. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: items_len > 0; keys_len == items_len; *len <= items_len. Initialise *len to 0. Weight is finite and nonnegative. Zero weight is ignored.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `items` holds the updated identifiers. `keys` holds nonpositive selection keys, possibly negative infinity. `*len` counts used slots. Keep all three between calls. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t items[] = {1, 2, 3};
    double keys[] = {0, 0, 0};
    size_t len = 0;
    int32_t status = rm_sampling_weighted_reservoir_offer(items, sizeof items / sizeof items[0], keys, sizeof keys / sizeof keys[0], &len, 7, 2, next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("items:");
    for (size_t i = 0; i < sizeof items / sizeof items[0]; ++i) {
        printf(" %" PRIu64 "", items[i]);
    }
    putchar('\n');
    printf("keys:");
    for (size_t i = 0; i < sizeof keys / sizeof keys[0]; ++i) {
        printf(" %.17g", keys[i]);
    }
    putchar('\n');
    printf("len=%zu\n", len);
    return 0;
}
```

```text
status=0
items: 7 2 3
keys: -0.067497436989257142 0 0
len=1
```

**Method:** Gives each item a random key from its weight and keeps the items with the best keys.

### `alias_build`

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Call:**

```c
int32_t rm_sampling_alias_build(const uint64_t *weights, size_t weights_len, uint64_t *threshold, size_t threshold_len, uint32_t *alias, size_t alias_len, uint32_t *work, size_t work_len, uint64_t *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | `const uint64_t *` | none | (whole numbers, no unit): the weight of each item. | not empty, fewer than 2^32 items, sum from 1 to below 2^64. Caller-owned memory; required, including at length 0. |
| `weights_len` | `size_t` | none | Number of elements available at `weights`; must match the buffer limits below. | See the stated range and function limits. |
| `threshold` | `uint64_t *` | none | Built alias thresholds; same nonzero length as alias. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `threshold_len` | `size_t` | none | Number of elements available at `threshold`; must match the buffer limits below. | See the stated range and function limits. |
| `alias` | `uint32_t *` | none | Built alias indices; each below table length. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `alias_len` | `size_t` | none | Number of elements available at `alias`; must match the buffer limits below. | See the stated range and function limits. |
| `work` | `uint32_t *` | none | Scratch buffer with one entry per weight. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `work_len` | `size_t` | none | Number of elements available at `work`; must match the buffer limits below. | See the stated range and function limits. |
| `out` | `uint64_t *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: All buffers have the weight count, which is positive and below 2^32. The weight sum is from 1 through 2^64 - 1.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `*out` is the `uint64_t` weight sum. `threshold` and `alias` hold the prepared table. `work` is scratch space. Keep the table and its sum together. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
int main(void) {
    rm_sampling_error_detail detail;
    uint64_t weights[] = {1, 2, 3};
    uint64_t threshold[] = {3, 6, 6};
    uint32_t alias[] = {2, 1, 2};
    uint32_t work[] = {0, 0, 0};
    uint64_t out = 0;
    int32_t status = rm_sampling_alias_build(weights, sizeof weights / sizeof weights[0], threshold, sizeof threshold / sizeof threshold[0], alias, sizeof alias / sizeof alias[0], work, sizeof work / sizeof work[0], &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("threshold:");
    for (size_t i = 0; i < sizeof threshold / sizeof threshold[0]; ++i) {
        printf(" %" PRIu64 "", threshold[i]);
    }
    putchar('\n');
    printf("alias:");
    for (size_t i = 0; i < sizeof alias / sizeof alias[0]; ++i) {
        printf(" %" PRIu32 "", alias[i]);
    }
    putchar('\n');
    printf("out=%" PRIu64 "\n", out);
    return 0;
}
```

```text
status=0
threshold: 3 6 6
alias: 2 1 2
out=6
```

**Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

### `alias_sample`

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Call:**

```c
int32_t rm_sampling_alias_sample(const uint64_t *threshold, size_t threshold_len, const uint32_t *alias, size_t alias_len, uint64_t total, rm_sampling_next_u64 next_u64, void *ctx, size_t *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `threshold` | `const uint64_t *` | none | and `alias` (the table from `alias_build`): not empty, same length. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `threshold_len` | `size_t` | none | Number of elements available at `threshold`; must match the buffer limits below. | See the stated range and function limits. |
| `alias` | `const uint32_t *` | none | Built alias indices; each below table length. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `alias_len` | `size_t` | none | Number of elements available at `alias`; must match the buffer limits below. | See the stated range and function limits. |
| `total` | `uint64_t` | none | (whole number): the sum from `alias_build`. | 1 or more. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `size_t *` | none | Caller-owned output; see Result and the length limits. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: Table arrays have the same positive length below 2^32. Use a table and total from the same successful build. Each alias index is below the table length.

**Result:** `int32_t` status: 0 for success; otherwise an error code. The number of the chosen item, from 0. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t threshold[] = {3, 6, 6};
    uint32_t alias[] = {2, 1, 2};
    size_t out = 0;
    int32_t status = rm_sampling_alias_sample(threshold, sizeof threshold / sizeof threshold[0], alias, sizeof alias / sizeof alias[0], 6, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%zu\n", out);
    return 0;
}
```

```text
status=0
out=1
```

**Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

### `stratified`

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Call:**

```c
int32_t rm_sampling_stratified(double *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_stratified_f32(float *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `double *` | none | (a list that you own): its length is the number of parts. | from 1 to below 2^32. Caller-owned memory; required, including at length 0. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: 1 <= out_len < 2^32.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `out` holds coordinates in stratum order. Rounding can reach a stratum boundary. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out[] = {0, 0, 0};
    int32_t status = rm_sampling_stratified(out, sizeof out / sizeof out[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %.17g", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 0.20601132958329826 0.5824802602573661 0.86043440760695133
```

**Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

### `latin_hypercube`

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Call:**

```c
int32_t rm_sampling_latin_hypercube(size_t n, double *out, size_t out_len, uint32_t *perm, size_t perm_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_latin_hypercube_f32(size_t n, float *out, size_t out_len, uint32_t *perm, size_t perm_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | (a count): the number of points. | from 1 to below 2^32. |
| `out` | `double *` | none | (a list that you own): the points. Its length is a multiple of `n`, at least `n`. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `perm` | `uint32_t *` | none | (a list that you own): work space with `n` places. Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `perm_len` | `size_t` | none | Number of elements available at `perm`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: 1 <= n < 2^32; out_len >= n; out_len is divisible by n; perm_len == n.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `out` holds coordinates in point-major order. There are `n` points and `out_len / n` dimensions. `perm` is scratch space. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out[] = {0, 0, 0, 0};
    uint32_t perm[] = {0, 0};
    int32_t status = rm_sampling_latin_hypercube(2, out, sizeof out / sizeof out[0], perm, sizeof perm / sizeof perm[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %.17g", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 0.37372039038604915 0.37372039038604915 0.79065161141042695 0.79065161141042695
```

**Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

### `alias_weights_from_float`

**In plain words:** Converts weights with fractions into whole-number weights. Use it before you make an alias table.

**Call:**

```c
int32_t rm_sampling_alias_weights_from_float(const double *weights, size_t weights_len, uint64_t *scaled, size_t scaled_len, uint32_t *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_alias_weights_from_float_f32(const float *weights, size_t weights_len, uint64_t *scaled, size_t scaled_len, uint32_t *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | `const double *` | none | weights: finite, nonnegative, not empty, not all zero; scaled: same length as weights Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `weights_len` | `size_t` | none | Number of elements available at `weights`; must match the buffer limits below. | See the stated range and function limits. |
| `scaled` | `uint64_t *` | none | weights: finite, nonnegative, not empty, not all zero; scaled: same length as weights Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `scaled_len` | `size_t` | none | Number of elements available at `scaled`; must match the buffer limits below. | See the stated range and function limits. |
| `out` | `uint32_t *` | none | weights: finite, nonnegative, not empty, not all zero; scaled: same length as weights Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: weights: finite, nonnegative, not empty, not all zero; scaled: same length as weights.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `*out` is the `uint32_t` count of positive weights that became zero. `scaled` holds one `uint64_t` weight per input. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
int main(void) {
    rm_sampling_error_detail detail;
    double weights[] = {1, 2, 3};
    uint64_t scaled[] = {0, 0, 0};
    uint32_t out = 0;
    int32_t status = rm_sampling_alias_weights_from_float(weights, sizeof weights / sizeof weights[0], scaled, sizeof scaled / sizeof scaled[0], &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("scaled:");
    for (size_t i = 0; i < sizeof scaled / sizeof scaled[0]; ++i) {
        printf(" %" PRIu64 "", scaled[i]);
    }
    putchar('\n');
    printf("out=%" PRIu32 "\n", out);
    return 0;
}
```

```text
status=0
scaled: 2305843009213693952 4611686018427387904 6917529027641081856
out=0
```

**Method:** Splits binary weights into integer parts and chooses a common power of two.

### `alias_build_float`

**In plain words:** Prepares an alias table from weights that can have fractions. Use it once, then pick many times.

**Call:**

```c
int32_t rm_sampling_alias_build_float(const double *weights, size_t weights_len, uint64_t *scaled, size_t scaled_len, uint64_t *threshold, size_t threshold_len, uint32_t *alias, size_t alias_len, uint32_t *work, size_t work_len, uint64_t *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_alias_build_float_f32(const float *weights, size_t weights_len, uint64_t *scaled, size_t scaled_len, uint64_t *threshold, size_t threshold_len, uint32_t *alias, size_t alias_len, uint32_t *work, size_t work_len, uint64_t *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | `const double *` | none | weights: finite, nonnegative, not empty, not all zero; all buffers: same length as weights Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `weights_len` | `size_t` | none | Number of elements available at `weights`; must match the buffer limits below. | See the stated range and function limits. |
| `scaled` | `uint64_t *` | none | weights: finite, nonnegative, not empty, not all zero; all buffers: same length as weights Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `scaled_len` | `size_t` | none | Number of elements available at `scaled`; must match the buffer limits below. | See the stated range and function limits. |
| `threshold` | `uint64_t *` | none | weights: finite, nonnegative, not empty, not all zero; all buffers: same length as weights Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `threshold_len` | `size_t` | none | Number of elements available at `threshold`; must match the buffer limits below. | See the stated range and function limits. |
| `alias` | `uint32_t *` | none | weights: finite, nonnegative, not empty, not all zero; all buffers: same length as weights Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `alias_len` | `size_t` | none | Number of elements available at `alias`; must match the buffer limits below. | See the stated range and function limits. |
| `work` | `uint32_t *` | none | weights: finite, nonnegative, not empty, not all zero; all buffers: same length as weights Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `work_len` | `size_t` | none | Number of elements available at `work`; must match the buffer limits below. | See the stated range and function limits. |
| `out` | `uint64_t *` | none | weights: finite, nonnegative, not empty, not all zero; all buffers: same length as weights Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: weights: finite, nonnegative, not empty, not all zero; all buffers: same length as weights.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `*out` is the `uint64_t` scaled weight sum. `scaled` holds whole-number weights. `threshold` and `alias` form the table. `work` is scratch space. Each buffer has one entry per weight. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
int main(void) {
    rm_sampling_error_detail detail;
    double weights[] = {1, 2, 3};
    uint64_t scaled[] = {0, 0, 0};
    uint64_t threshold[] = {3, 6, 6};
    uint32_t alias[] = {2, 1, 2};
    uint32_t work[] = {0, 0, 0};
    uint64_t out = 0;
    int32_t status = rm_sampling_alias_build_float(weights, sizeof weights / sizeof weights[0], scaled, sizeof scaled / sizeof scaled[0], threshold, sizeof threshold / sizeof threshold[0], alias, sizeof alias / sizeof alias[0], work, sizeof work / sizeof work[0], &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("scaled:");
    for (size_t i = 0; i < sizeof scaled / sizeof scaled[0]; ++i) {
        printf(" %" PRIu64 "", scaled[i]);
    }
    putchar('\n');
    printf("threshold:");
    for (size_t i = 0; i < sizeof threshold / sizeof threshold[0]; ++i) {
        printf(" %" PRIu64 "", threshold[i]);
    }
    putchar('\n');
    printf("alias:");
    for (size_t i = 0; i < sizeof alias / sizeof alias[0]; ++i) {
        printf(" %" PRIu32 "", alias[i]);
    }
    putchar('\n');
    printf("out=%" PRIu64 "\n", out);
    return 0;
}
```

```text
status=0
scaled: 2305843009213693952 4611686018427387904 6917529027641081856
threshold: 6917529027641081856 13835058055282163712 13835058055282163712
alias: 2 1 2
out=13835058055282163712
```

**Method:** Scales weights to whole numbers, then uses the Walker and Vose alias method.

### `poisson`

**In plain words:** Gives you a random count of events in a fixed time. Use it when events arrive at a steady average rate.

**Call:**

```c
int32_t rm_sampling_poisson(double mean, uint64_t *out, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_poisson_f32(float mean, uint64_t *out, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `double` | none | mean: finite, at least 0 and below 2^53 (2^24 for f32) | See the stated range and function limits. |
| `out` | `uint64_t *` | none | mean: finite, at least 0 and below 2^53 (2^24 for f32) Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: mean: finite, at least 0 and below 2^53 (2^24 for f32).

**Result:** `int32_t` status: 0 for success; otherwise an error code. A whole-number event count, 0 or more. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t out = 0;
    int32_t status = rm_sampling_poisson(4, &out, next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%" PRIu64 "\n", out);
    return 0;
}
```

```text
status=0
out=20
```

**Method:** Splits the count with gamma samples, then counts exponential arrivals.

### `binomial`

**In plain words:** Gives you the number of successes in a fixed number of tries. Each try has the same chance of success.

**Call:**

```c
int32_t rm_sampling_binomial(uint64_t n, double p, uint64_t *out, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_binomial_f32(uint64_t n, float p, uint64_t *out, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | n: below 2^53 (2^24 for f32); p: finite, from 0 to 1 | See the stated range and function limits. |
| `p` | `double` | none | n: below 2^53 (2^24 for f32); p: finite, from 0 to 1 | See the stated range and function limits. |
| `out` | `uint64_t *` | none | n: below 2^53 (2^24 for f32); p: finite, from 0 to 1 Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: n: below 2^53 (2^24 for f32); p: finite, from 0 to 1.

**Result:** `int32_t` status: 0 for success; otherwise an error code. A whole-number count from 0 through n. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t out = 0;
    int32_t status = rm_sampling_binomial(10, 0.4, &out, next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%" PRIu64 "\n", out);
    return 0;
}
```

```text
status=0
out=0
```

**Method:** Splits with beta samples, then uses Bernoulli trials.

### `hypergeometric`

**In plain words:** Gives you the number of marked items in a sample without replacement. Use it when an item cannot be picked twice.

**Call:**

```c
int32_t rm_sampling_hypergeometric(uint64_t population, uint64_t successes, uint64_t draws, uint64_t *out, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `population` | `uint64_t` | none | population: below 2^32; successes and draws: at most population | See the stated range and function limits. |
| `successes` | `uint64_t` | none | population: below 2^32; successes and draws: at most population | See the stated range and function limits. |
| `draws` | `uint64_t` | none | population: below 2^32; successes and draws: at most population | See the stated range and function limits. |
| `out` | `uint64_t *` | none | population: below 2^32; successes and draws: at most population Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: population: below 2^32; successes and draws: at most population.

**Result:** `int32_t` status: 0 for success; otherwise an error code. A count from max(0, draws + successes - population) through min(draws, successes). Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    uint64_t out = 0;
    int32_t status = rm_sampling_hypergeometric(20, 8, 5, &out, next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%" PRIu64 "\n", out);
    return 0;
}
```

```text
status=0
out=0
```

**Method:** Uses exact whole-number trials without replacement.

### `multinomial`

**In plain words:** Splits a fixed number of events among groups with the chances that you choose. The group counts add up to the total.

**Call:**

```c
int32_t rm_sampling_multinomial(uint64_t n, const double *weights, size_t weights_len, uint64_t *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_multinomial_f32(uint64_t n, const float *weights, size_t weights_len, uint64_t *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | n: below 2^53 (2^24 for f32); weights: nonempty, finite, nonnegative, finite positive sum; output count: equals weights length | See the stated range and function limits. |
| `weights` | `const double *` | none | n: below 2^53 (2^24 for f32); weights: nonempty, finite, nonnegative, finite positive sum; output count: equals weights length Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `weights_len` | `size_t` | none | Number of elements available at `weights`; must match the buffer limits below. | See the stated range and function limits. |
| `out` | `uint64_t *` | none | n: below 2^53 (2^24 for f32); weights: nonempty, finite, nonnegative, finite positive sum; output count: equals weights length Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: n: below 2^53 (2^24 for f32); weights: nonempty, finite, nonnegative, finite positive sum; output count: equals weights length.

**Result:** `int32_t` status: 0 for success; otherwise an error code. Whole-number counts with sum n, one for each weight. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double weights[] = {1, 2, 3};
    uint64_t out[] = {0, 0, 0};
    int32_t status = rm_sampling_multinomial(10, weights, sizeof weights / sizeof weights[0], out, sizeof out / sizeof out[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %" PRIu64 "", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 0 0 10
```

**Method:** Draws successive conditional binomial counts.

### `dirichlet`

**In plain words:** Gives you a random set of fractions that add up to 1. Use it for the shares of several groups.

**Call:**

```c
int32_t rm_sampling_dirichlet(const double *alpha, size_t alpha_len, double *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_dirichlet_f32(const float *alpha, size_t alpha_len, float *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `const double *` | none | alpha: nonempty, each finite and positive; output: same length as alpha Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `alpha_len` | `size_t` | none | Number of elements available at `alpha`; must match the buffer limits below. | See the stated range and function limits. |
| `out` | `double *` | none | alpha: nonempty, each finite and positive; output: same length as alpha Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: alpha: nonempty, each finite and positive; output: same length as alpha.

**Result:** `int32_t` status: 0 for success; otherwise an error code. Fractions in [0, 1] with sum 1 within rounding error. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double alpha[] = {2, 3, 4};
    double out[] = {0, 0, 0};
    int32_t status = rm_sampling_dirichlet(alpha, sizeof alpha / sizeof alpha[0], out, sizeof out / sizeof out[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %.17g", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 0.25297641435395035 0.33486241131753475 0.4121611743285149
```

**Method:** Draws one gamma value per shape and divides each by their sum.

### `fisher_f`

**In plain words:** Gives you a random ratio of two measures of spread. Use it for an F test.

**Call:**

```c
int32_t rm_sampling_fisher_f(double d1, double d2, double *out, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_fisher_f_f32(float d1, float d2, float *out, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` | none | d1 and d2: finite and positive | See the stated range and function limits. |
| `d2` | `double` | none | d1 and d2: finite and positive | See the stated range and function limits. |
| `out` | `double *` | none | d1 and d2: finite and positive Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: d1 and d2: finite and positive.

**Result:** `int32_t` status: 0 for success; otherwise an error code. A nonnegative ratio with no unit. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_fisher_f(4, 8, &out, next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=1.2275606248749398
```

**Method:** Divides two chi-squared samples after scaling by their degrees of freedom.

### `normal_truncated`

**In plain words:** Gives you a bell-curve number inside two limits. The centre is 0 and the spread is 1.

**Call:**

```c
int32_t rm_sampling_normal_truncated(double lower, double upper, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_normal_truncated_f32(float lower, float upper, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lower` | `double` | none | lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `upper` | `double` | none | lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | none | lower and upper: not NaN, may be infinite, lower < upper Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: lower and upper: not NaN, may be infinite, lower < upper.

**Result:** `int32_t` status: 0 for success; otherwise an error code. A finite standard normal value between lower and upper. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `invalid_input` can name `a` if a standardised tail limit, after mirroring, exceeds 2^32. Use a less extreme interval.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_normal_truncated(-1, 1, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=0.23606797749978958
```

**Method:** Uses rejection from a uniform interval, a normal sample or a normal tail.

### `normal_between`

**In plain words:** Gives you a bell-curve number inside two limits, with the centre and spread that you choose.

**Call:**

```c
int32_t rm_sampling_normal_between(double mean, double std_dev, double lower, double upper, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_normal_between_f32(float mean, float std_dev, float lower, float upper, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `double` | result unit | mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `std_dev` | `double` | result unit | mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `lower` | `double` | result unit | mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `upper` | `double` | result unit | mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | result unit | mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper.

**Result:** `int32_t` status: 0 for success; otherwise an error code. A finite value between lower and upper, in the unit of mean. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision. `invalid_input` can name `a` if a standardised tail limit, after mirroring, exceeds 2^32. Use a less extreme interval.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_normal_between(4, 2, 10, 14, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=10.081746318118789
```

**Method:** Scales a standard normal sample restricted to the transformed limits.

### `cholesky_lower`

**In plain words:** Prepares a matrix that describes how several measurements vary together. Use it before multivariate normal sampling.

**Call:**

```c
int32_t rm_sampling_cholesky_lower(const double *covariance, size_t covariance_len, size_t n, double *lower, size_t lower_len, rm_sampling_error_detail *detail);
int32_t rm_sampling_cholesky_lower_f32(const float *covariance, size_t covariance_len, size_t n, float *lower, size_t lower_len, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `covariance` | `const double *` | none | n: positive; covariance: n*n finite entries, exactly symmetric, positive definite; lower: n*n entries Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `covariance_len` | `size_t` | none | Number of elements available at `covariance`; must match the buffer limits below. | See the stated range and function limits. |
| `n` | `size_t` | none | n: positive; covariance: n*n finite entries, exactly symmetric, positive definite; lower: n*n entries | See the stated range and function limits. |
| `lower` | `double *` | none | n: positive; covariance: n*n finite entries, exactly symmetric, positive definite; lower: n*n entries Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `lower_len` | `size_t` | none | Number of elements available at `lower`; must match the buffer limits below. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: n: positive; covariance: n*n finite entries, exactly symmetric, positive definite; lower: n*n entries.

**Result:** `int32_t` status: 0 for success; otherwise an error code. A row-major lower triangular matrix L such that L times its transpose is the covariance matrix. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
int main(void) {
    rm_sampling_error_detail detail;
    double covariance[] = {4, 2, 2, 3};
    double lower[] = {2, 0, 1, 1};
    int32_t status = rm_sampling_cholesky_lower(covariance, sizeof covariance / sizeof covariance[0], 2, lower, sizeof lower / sizeof lower[0], &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("lower:");
    for (size_t i = 0; i < sizeof lower / sizeof lower[0]; ++i) {
        printf(" %.17g", lower[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
lower: 2 0 1 1.4142135623730951
```

**Method:** Uses Cholesky factorisation to obtain a lower triangular matrix.

### `multivariate_normal`

**In plain words:** Gives you several bell-curve numbers that can vary together. Use it for measurements that have shared noise.

**Call:**

```c
int32_t rm_sampling_multivariate_normal(const double *mean, size_t mean_len, const double *lower, size_t lower_len, double *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_multivariate_normal_f32(const float *mean, size_t mean_len, const float *lower, size_t lower_len, float *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `const double *` | result unit | mean: finite nonempty vector; lower: n*n finite entries with positive diagonal; output: n entries, n = mean length Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `mean_len` | `size_t` | none | Number of elements available at `mean`; must match the buffer limits below. | See the stated range and function limits. |
| `lower` | `const double *` | none | mean: finite nonempty vector; lower: n*n finite entries with positive diagonal; output: n entries, n = mean length Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `lower_len` | `size_t` | none | Number of elements available at `lower`; must match the buffer limits below. | See the stated range and function limits. |
| `out` | `double *` | result unit | mean: finite nonempty vector; lower: n*n finite entries with positive diagonal; output: n entries, n = mean length Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: mean: finite nonempty vector; lower: n*n finite entries with positive diagonal; output: n entries, n = mean length.

**Result:** `int32_t` status: 0 for success; otherwise an error code. One value per mean entry, in the unit of that entry. Unit: result unit.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double mean[] = {10, 20};
    double lower[] = {2, 0, 1, 1};
    double out[] = {0, 0};
    int32_t status = rm_sampling_multivariate_normal(mean, sizeof mean / sizeof mean[0], lower, sizeof lower / sizeof lower[0], out, sizeof out / sizeof out[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %.17g", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 13.200891952472533 20.742841015895575
```

**Method:** Computes mean + L z from independent standard normal values z.

### `unit_sphere`

**In plain words:** Gives you a random direction on a sphere with radius 1. All directions have the same chance.

**Call:**

```c
int32_t rm_sampling_unit_sphere(double *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_unit_sphere_f32(float *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `double *` | none | output length: 1 through 2^32 - 1 Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: output length: 1 through 2^32 - 1.

**Result:** `int32_t` status: 0 for success; otherwise an error code. Coordinates with length 1, within rounding error; no unit. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out[] = {0, 0, 0};
    int32_t status = rm_sampling_unit_sphere(out, sizeof out / sizeof out[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %.17g", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 0.86005660795762084 -0.46086454907576146 -0.21887553201220683
```

**Method:** Divides a vector of independent normal values by its length.

### `unit_ball`

**In plain words:** Gives you a random point inside a ball with radius 1. Equal volumes have equal chances.

**Call:**

```c
int32_t rm_sampling_unit_ball(double *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_unit_ball_f32(float *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `double *` | none | output length: 1 through 2^32 - 1 Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: output length: 1 through 2^32 - 1.

**Result:** `int32_t` status: 0 for success; otherwise an error code. Coordinates with length at most 1, within rounding error; no unit. Unit: none.
Output values use the types of the writable pointers in the declaration. `_len` arguments count elements, not bytes.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out[] = {0, 0, 0};
    int32_t status = rm_sampling_unit_ball(out, sizeof out / sizeof out[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %.17g", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 0.73259591082618913 -0.39256425794974525 -0.18643809982790163
```

**Method:** Scales a random unit direction by U^(1/d).

### `latin_hypercube_centered`

**In plain words:** Makes points at the centres of equal parts in each dimension. Use it to cover each dimension evenly without random offsets.

**Call:**

```c
int32_t rm_sampling_latin_hypercube_centered(size_t n, double *out, size_t out_len, uint32_t *perm, size_t perm_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_latin_hypercube_centered_f32(size_t n, float *out, size_t out_len, uint32_t *perm, size_t perm_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries | See the stated range and function limits. |
| `out` | `double *` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `perm` | `uint32_t *` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `perm_len` | `size_t` | none | Number of elements available at `perm`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `out` holds midpoint coordinates in point-major order. There are `n` points and `out_len / n` dimensions. `perm` is scratch space. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out[] = {0, 0, 0, 0};
    uint32_t perm[] = {0, 0};
    int32_t status = rm_sampling_latin_hypercube_centered(2, out, sizeof out / sizeof out[0], perm, sizeof perm / sizeof perm[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %.17g", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 0.25 0.25 0.75 0.75
```

**Method:** Permutes the midpoint values (2*j + 1)/(2*n) in each dimension.

### `jittered_grid`

**In plain words:** Splits a cube into equal cells and puts one random point in each cell. Use it to cover the whole cube evenly.

**Call:**

```c
int32_t rm_sampling_jittered_grid(uint32_t k, size_t d, double *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_jittered_grid_f32(uint32_t k, size_t d, float *out, size_t out_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint32_t` | none | k and d: positive; k^d: below 2^32; output length: k^d*d | See the stated range and function limits. |
| `d` | `size_t` | none | k and d: positive; k^d: below 2^32; output length: k^d*d | See the stated range and function limits. |
| `out` | `double *` | none | k and d: positive; k^d: below 2^32; output length: k^d*d Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: k and d: positive; k^d: below 2^32; output length: k^d*d.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `out` holds `k^d` points, each with `d` coordinates, in point-major order. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out[] = {0, 0, 0, 0, 0, 0, 0, 0};
    int32_t status = rm_sampling_jittered_grid(2, 2, out, sizeof out / sizeof out[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %.17g", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 0.3090169943749474 0.37372039038604915 0.29065161141042689 0.80901699437494745 0.87372039038604909 0.29065161141042689 0.80901699437494745 0.87372039038604909
```

**Method:** Adds a uniform offset to each cell coordinate and divides by k.

### `reservoir_skip_start`

**In plain words:** Starts a stream sample that can skip items. First fill the reservoir with the first k items.

**Call:**

```c
int32_t rm_sampling_reservoir_skip_start(uint64_t k, double *out, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_reservoir_skip_start_f32(uint64_t k, float *out, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint64_t` | none | k: positive 64-bit count | See the stated range and function limits. |
| `out` | `double *` | none | k: positive 64-bit count Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: k: positive 64-bit count.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `*out` is the initial weight `w`, with no physical unit. Rounding can reach an endpoint.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_reservoir_skip_start(3, &out, next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=0.95599911532237281
```

**Method:** Initialises Algorithm L with W = exp(ln(U)/k).

### `reservoir_skip_next`

**In plain words:** Tells you how many stream items to skip and which sample place to replace. Use the returned weight for the next call.

**Call:**

```c
int32_t rm_sampling_reservoir_skip_next(uint64_t k, double *w, uint64_t *out, uint64_t *slot, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
int32_t rm_sampling_reservoir_skip_next_f32(uint64_t k, float *w, uint64_t *out, uint64_t *slot, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint64_t` | none | k: positive 64-bit count; w: finite, strictly between 0 and 1 | See the stated range and function limits. |
| `w` | `double *` | none | k: positive 64-bit count; w: finite, strictly between 0 and 1 Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out` | `uint64_t *` | none | k: positive 64-bit count; w: finite, strictly between 0 and 1 Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `slot` | `uint64_t *` | none | k: positive 64-bit count; w: finite, strictly between 0 and 1 Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: k: positive 64-bit count; w: finite, strictly between 0 and 1.

**Result:** `int32_t` status: 0 for success; otherwise an error code. `*w` is the updated weight. `*out` counts skipped items. `*slot` is the index to replace, from 0 through `k - 1`. Keep `w` for the next call. No physical unit.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence` (3): a retry limit was reached. Check the random source. `no_value` (2): a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double w = 0.5;
    uint64_t out = 0;
    uint64_t slot = 0;
    int32_t status = rm_sampling_reservoir_skip_next(3, &w, &out, &slot, next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("w=%.17g\n", w);
    printf("out=%" PRIu64 "\n", out);
    printf("slot=%" PRIu64 "\n", slot);
    return 0;
}
```

```text
status=0
w=0.4779995576611864
out=0
slot=1
```

**Method:** Uses Algorithm L: a geometric skip, a uniform slot and a multiplicative weight update.

### `von_mises`

**In plain words:** Gives you a random direction on a circle, as an angle in radians. Most directions fall near a location you choose.

**Call:**

```c
int32_t rm_sampling_von_mises(double location, double concentration, rm_sampling_next_u64 next_u64, void *ctx, double *out, rm_sampling_error_detail *detail);
int32_t rm_sampling_von_mises_f32(float location, float concentration, rm_sampling_next_u64 next_u64, void *ctx, float *out, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | `double` | radians | The most likely angle. | finite. |
| `concentration` | `double` | none | How strongly the angles cluster around the location. 0 gives no preferred side. | finite, from 0 to 1e15. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `out` | `double *` | none | Caller-owned output; required. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

**Result:** `int32_t` status: 0 for success; otherwise an error code. An angle in `(-pi, pi]`. Unit: radians.

**Errors:** `null_pointer` (4): supply each required pointer and callback. `panic` (5) or `unknown_error` (6): report the failure. `invalid_input` (1): `location` is not finite, or `concentration` is not finite, is negative or is above 1e15; `out` is not changed. `no_convergence` (3): the try limit was reached. Check the random source.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out = 0;
    int32_t status = rm_sampling_von_mises(0, 2, next_word, &index, &out, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out=%.17g\n", out);
    return 0;
}
```

```text
status=0
out=0.27115868330234211
```

**Method:** Rejection from a wrapped Cauchy curve for a concentration of 0.001 or more, and a uniform proposal below. Each try draws two words.

### `rm_sampling_error_kind`

**In plain words:** Reads the kind from a status code.

**Call:** `int32_t rm_sampling_error_kind(int32_t code);`

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| code | `int32_t` | none | Any status code. | See the stated range and function limits. |

**Result:** `int32_t`, no unit. The low byte of the code.

**Errors:** None.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
int main(void) {
    printf("%" PRId32 "\n", rm_sampling_error_kind(257));
    return 0;
}
```

```text
1
```

**Method:** Decodes the low byte of the status.

### `rm_sampling_error_kind_name`

**In plain words:** Gives the name of the kind in a status code.

**Call:** `const char * rm_sampling_error_kind_name(int32_t code);`

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| code | `int32_t` | none | Any status code. | See the stated range and function limits. |

**Result:** `const char *`, no unit. A static NUL-terminated kind name. Do not free it.

**Errors:** None.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
int main(void) {
    puts(rm_sampling_error_kind_name(257));
    return 0;
}
```

```text
invalid_input
```

**Method:** Decodes the low byte of the status.

### `rm_sampling_version`

**In plain words:** Gives the library version.

**Call:** `const char * rm_sampling_version(void);`

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | none | none | No input. | See the stated range and function limits. |

**Result:** `const char *`, no unit. A static NUL-terminated string. Do not free it.

**Errors:** None.

**Example:**

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
int main(void) {
    puts(rm_sampling_version());
    return 0;
}
```

```text
0.1.2
```

**Method:** Reads the stored version.

### `rm_sampling_latin_hypercube_centred`

**In plain words:** Makes the same points as `rm_sampling_latin_hypercube_centered`.

**Call:**

```c
RM_SAMPLING_DEPRECATED("use rm_sampling_latin_hypercube_centered") int32_t rm_sampling_latin_hypercube_centred(size_t n, double *out, size_t out_len, uint32_t *perm, size_t perm_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
RM_SAMPLING_DEPRECATED("use rm_sampling_latin_hypercube_centered_f32") int32_t rm_sampling_latin_hypercube_centred_f32(size_t n, float *out, size_t out_len, uint32_t *perm, size_t perm_len, rm_sampling_next_u64 next_u64, void *ctx, rm_sampling_error_detail *detail);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries | See the stated range and function limits. |
| `out` | `double *` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `out_len` | `size_t` | none | Number of elements available at `out`; must match the buffer limits below. | See the stated range and function limits. |
| `perm` | `uint32_t *` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries Caller-owned memory; required, including at length 0. | See the stated range and function limits. |
| `perm_len` | `size_t` | none | Number of elements available at `perm`; must match the buffer limits below. | See the stated range and function limits. |
| `next_u64` | `rm_sampling_next_u64` | none | Required callback; returns 64 uniform random bits. | See the stated range and function limits. |
| `ctx` | `void *` | none | Your source state; may be null if the callback accepts it. | See the stated range and function limits. |
| `detail` | `rm_sampling_error_detail *` | none | Optional output; caller-owned error record, or null. | See the stated range and function limits. |

Limits: n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries.

**Result:** `int32_t` status and caller-owned coordinates with no unit.

**Errors:** The same errors as `rm_sampling_latin_hypercube_centered`.
Both old declarations are deprecated. Use `centered` for new code.

**Example:** Use the current spelling in new code.


```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sampling.h"
static uint64_t next_word(void *ctx) {
    static const uint64_t words[] = {
        UINT64_C(0x9e3779b97f4a7c15), UINT64_C(0xbf58476d1ce4e5b9),
        UINT64_C(0x94d049bb133111eb)
    };
    size_t *index = ctx;
    uint64_t word = words[*index % 3];
    *index += 1;
    return word;
}
int main(void) {
    size_t index = 0;
    rm_sampling_error_detail detail;
    double out[] = {0, 0, 0, 0};
    uint32_t perm[] = {0, 0};
    int32_t status = rm_sampling_latin_hypercube_centered(2, out, sizeof out / sizeof out[0], perm, sizeof perm / sizeof perm[0], next_word, &index, &detail);
    printf("status=%" PRId32 "\n", status);
    if (status != 0) {
        printf("%s %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("out:");
    for (size_t i = 0; i < sizeof out / sizeof out[0]; ++i) {
        printf(" %.17g", out[i]);
    }
    putchar('\n');
    return 0;
}
```

```text
status=0
out: 0.25 0.25 0.75 0.75
```

**Method:** Forwards to the `centered` declaration of the same precision.

## Errors

Every sampler returns `int32_t`. Zero means success. An error tied to a named C
argument has code `kind + 256 * (position + 1)`, with a zero-based position;
an error with no argument returns the kind alone. Decode the low byte with
`rm_sampling_error_kind(code)`, or obtain its static NUL-terminated name with
`rm_sampling_error_kind_name(code)`. Do not free returned strings, including
`rm_sampling_version()`.

| Kind | Name | Meaning |
|---|---|---|
| 0 | `ok` | Success |
| 1 | `invalid_input` | Invalid parameter or buffer length |
| 2 | `no_value` | Result cannot be represented as a finite value |
| 3 | `no_convergence` | A rejection loop reached its round limit |
| 4 | `null_pointer` | Required pointer or callback is null |
| 5 | `panic` | Internal Rust panic caught in a std build |
| 6 | `unknown_error` | Unrecognized core error variant |

For example, `1284 = 4 + 256 * (4 + 1)` means `null_pointer` at position 4 of
`rm_sampling_normal(mean, standard_deviation, next_u64, ctx, out, detail)`:
the C argument `out`.

Scalar outputs are written only on code 0. In/out buffers contain what the sampler
leaves, including partial changes on failure. Required null pointers are rejected
before any word is drawn, even for a zero-length slice; a null callback is also
an error. This rule does not apply to `ctx` or optional `detail`. Non-null pointers
must be aligned and valid for their declared lengths, with writable outputs and
no overlap between buffers or other mutable arguments. The library cannot check
these C memory requirements. No error handling uses shared mutable state.

### Error details

Every sampler takes an optional caller-owned `rm_sampling_error_detail *detail`
as its last argument. The three infallible metadata functions
`rm_sampling_error_kind`, `rm_sampling_error_kind_name`, and `rm_sampling_version`
do not take it. A null detail is allowed, never gives code 4, and does not alter
the return code. Use one struct for each call in progress; it must be aligned,
writable, and must not overlap another argument. The library writes the whole
struct once and stores no pointer to it. On code 0 all 208 bytes are zero.

The layout has size 208 on every target:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the return code. `field` is the core input name, while the code
identifies the C argument position; `field` is empty for `no_value` and
`no_convergence`. `reason` holds the core error text, `the pointer is null` for
a null pointer, or `the library had an internal error` for a caught panic.
Both text arrays are UTF-8 and NUL-terminated, truncated at a character boundary
if necessary.

The `set` bits declare which number fields are valid:

| Bit macro | Value | Field |
|---|---|---|
| `RM_SAMPLING_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_SAMPLING_DETAIL_FOUND` | 2 | `found` |
| `RM_SAMPLING_DETAIL_INDEX` | 4 | `index` |
| `RM_SAMPLING_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_SAMPLING_DETAIL_FOUND_VALUE` | 16 | `found_value` |

This library writes `set` as 0: no core error holds a number. The number fields
are all zero; read a number field only when its bit is set.


## Number types

Use the ending `_f32` for `float` inputs and outputs. For example,
`rm_sampling_uniform_open_f32(0, &out, NULL)` gives `0.000000059604644775390625`.
The plain `double` form for the same word gives `0.00000000000000011102230246251565`.
The existing integer-valued outputs of a sampler remain integer-valued in its float form.

The two float-weight alias operations also have `_ratio` and `_i64` forms.
`rm_ratio` has `int64_t num` and `int64_t den`. A zero denominator is an error.
A ratio is rounded once to `double`; an integer-valued ratio must fit exactly in `double`.
`_i64` takes `int64_t` weights and has the same output as `_ratio`.
This matters because C silently converts an `int64_t` to `double`, even above 2^53.
An `int32_t` can enter `_i64` without loss. Both forms reject 9007199254740993.
The alias result is already an exact integer; these forms preserve its existing type.
No indexed C operation returns an exact real ratio, so no `rm_ratio` output is needed.

Supply `values_work` with one writable `double` per weight, and its length, before `out`
and `detail`. This scratch belongs to the caller; the library allocates no memory.
All buffers must be disjoint. Scratch may change on failure; the scalar output changes
only on success. A short scratch buffer is an input error.
For example, weights `{1, 3}` passed to `rm_sampling_alias_weights_from_float_i64`
give scaled weights `{2305843009213693952, 6917529027641081856}` and discarded count `0`.
The ratios `{{1, 1}, {3, 1}}` passed to its `_ratio` form give the same output.
See the indexed coverage check for the indexed forms.

The ratio and integer columns of the index are `-` for the other samplers, so they
have no added ratio or integer forms. The existing `bernoulli_ratio` is a distinct
operation with unsigned numerator and denominator and keeps its signature.

The following complete example prints the three forms:

```c
/* Number forms use caller-owned conversion work. */
#include "ricemath_sampling.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    float sample = 0;
    uint64_t scaled[2] = {0, 0};
    double values[2] = {0, 0};
    uint32_t lost = 0;
    const int64_t integers[2] = {1, 3};
    const rm_ratio ratios[2] = {{1, 1}, {3, 1}};
    if (rm_sampling_uniform_open_f32(0, &sample, NULL) != 0) { return 1; }
    (void)printf("f32: %.24f\n", (double)sample);
    if (rm_sampling_alias_weights_from_float_i64(integers, 2, scaled, 2, values, 2, &lost, NULL) != 0) { return 1; }
    (void)printf("i64: %" PRIu64 " %" PRIu64 "; discarded=%" PRIu32 "\n", scaled[0], scaled[1], lost);
    if (rm_sampling_alias_weights_from_float_ratio(ratios, 2, scaled, 2, values, 2, &lost, NULL) != 0) { return 1; }
    (void)printf("ratio: %" PRIu64 " %" PRIu64 "; discarded=%" PRIu32 "\n", scaled[0], scaled[1], lost);
    return 0;
}
```

```text
f32: 0.000000059604644775390625
i64: 2305843009213693952 6917529027641081856; discarded=0
ratio: 2305843009213693952 6917529027641081856; discarded=0
```

### C number form coverage

`with_scalar_kernel`: no C binding; it takes a Rust closure.
`uniform_open_batch`: no C binding; Rust batch helper.
`stratified_batch`: no C binding; Rust batch helper.


- `double` is IEEE 754 binary64: 53 significant binary digits.
- `float` is IEEE 754 binary32: 24 significant binary digits.
- `uint64_t` is an unsigned 64-bit integer, from 0 through 18446744073709551615.
- `uint32_t` is an unsigned 32-bit integer. `size_t` counts array elements and depends on the platform.
- A location, a scale and its result share your chosen unit. A rate uses the inverse unit.
- Probabilities, shapes, indices and degrees of freedom have no physical unit.
- Rounding can give zero for a very small positive result, or reach a stratum boundary.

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

Install the Rust crate with `cargo add ricemath-sampling@0.1.2`.
If the registry does not have this version, build it from the source with
`cargo build --release -p ricemath-sampling-capi`.
See the [full release notes](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-sampling/issues).

## Technical notes

For firmware, with the Rust target installed, build the no_std static library:

```sh
cargo rustc --release -p ricemath-sampling-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

It is at `target/thumbv7em-none-eabihf/release/libricemath_sampling_capi.a`.
It holds a panic handler, so firmware must link one Rust static library only.
The host `std` build catches internal Rust panics and returns kind 5; the firmware
panic handler does not return.

The header `capi/include/ricemath_sampling.h` is generated from the C exports:

```sh
python3 -I tools/gen_capi.py
```

The gate checks that it matches. Do not edit the header by hand.


The complete example uses seed 42 for consecutive samples and seed 13 for a Pareto overflow.
See [capi/examples/example.c](https://github.com/ricemath/ricemath-sampling/blob/main/capi/examples/example.c). The gate checks both library variants.

<!-- expected output of capi/examples/example.c -->
```text
uniform_open 0.50000000000000011
standard_normal 1.0340455945312268
normal 8.9381167203282974
gamma 1.0804774217617457
alias total 10 3 3 2 1 2
choose_sorted 0 1 4
stratified_f32 0.0233568996 0.422236621 0.739331305 0.768263459
pareto 2 no_value 0.1.2 inversion result is not finite
```


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
