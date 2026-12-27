# Excel XLL

## Install

The native add-in supports **64-bit Excel for Windows only**. It is not signed
and not published. The add-in is never code-signed. There is no
signing step or certificate placeholder in the build.

### Build

Build the XLL from a checkout of the repository. The XLL stages are:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-sampling-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-sampling-capi --lib --crate-type staticlib -- --print native-static-libs
```

The reported native libraries go to `x86_64-w64-mingw32-gcc`, which
builds `excel-xll/src/xll.c` as a shared library. The XLL uses `-static-libgcc`,
so no MinGW GCC runtime DLL is needed. The output to install is
`target/xll/ricemath_sampling.xll`.

### Install and unblock

Do these steps by hand on your computer.

1. Copy `ricemath_sampling.xll` to a trusted folder that you control.
2. For a downloaded file, right-click the copied XLL, choose **Properties**,
   tick **Unblock** if shown, then select **Apply** and **OK** before adding it.
3. In 64-bit Windows Excel, use **File > Options > Add-ins**. Select
   **Excel Add-ins** in the Manage list, choose **Go**, then **Browse** to the
   XLL. Enable its checkbox and select **OK**.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. The XLL is
   never signed; review the file's origin before accepting any warning.
   Organizational policy may require you to obtain approval to load it.
5. Disable the Office.js add-in before using overlapping `SAMPLING.<ID>` names.

## Which route

Use the [Office.js add-in](excel.md) where custom functions are supported on web,
Mac and Windows. The XLL runs in Windows desktop Excel without a web server;
its native calls are intended to be faster on large sheets, although this
repository does not contain a comparative benchmark. Both routes register names
such as `SAMPLING.EXPONENTIAL`: **load only one route at a time**.

## Functions

All floating computations use `double` (`f64`). There are no `_f32` worksheet
functions. The table gives the exact argument order and underlying C function.
`R` is a rectangular numeric range consumed row by row. Every invocation starts
at its first cell. The XLL reinterprets each random cell's IEEE 754 bits as a
`uint64_t` word; it does not convert the cell's numeric value to an integer.
For example, `2^-1022` supplies the bit pattern `0x0010000000000000`.
This differs from the numeric-word conversion of Office.js. The caller must
supply suitable independent words; the add-in has no random generator.

Other integer scalars and integer-buffer cells are numeric whole numbers in
`[0, 2^53]`, with narrower core limits where applicable. Indices and `perm`,
`alias`, `work` entries fit `uint32_t`. Integer results are converted to Excel
numbers and can round above `2^53`; they are not returned as digit text.

Ranges are copied, not modified in place. Supply numeric ranges for buffers
such as `out`, `threshold`, `scaled` and `perm`; their lengths determine storage.
Successful array results spill as **one row**, flattened in row order, with a
16384-cell limit. The combined buffer capacity plus three must also fit that
limit. Matrices use row-major order, point sets use point-major order.

Unless stated otherwise, arguments and results are dimensionless. For a caller
quantity unit Q, location, mean, standard deviation, scale, bounds and sample
have unit Q; rate has unit 1/Q; shapes and probabilities have no unit. Numeric
parameters must meet the [C API domains](c-api.md#names-and-arguments).

| Excel name | Arguments and units | C function |
|---|---|---|
| `SAMPLING.UNIFORM_OPEN` | bits; all dimensionless | `rm_sampling_uniform_open` |
| `SAMPLING.UNIFORM_FINE` | rng; all dimensionless; rng: R | `rm_sampling_uniform_fine` |
| `SAMPLING.UNIFORM_BELOW` | n, rng; all dimensionless; rng: R | `rm_sampling_uniform_below` |
| `SAMPLING.ALIAS_BUILD` | weights, threshold, alias, work; all dimensionless | `rm_sampling_alias_build` |
| `SAMPLING.ALIAS_SAMPLE` | threshold, alias, total, rng; all dimensionless; rng: R | `rm_sampling_alias_sample` |
| `SAMPLING.ALIAS_WEIGHTS_FROM_FLOAT` | weights, scaled; all dimensionless | `rm_sampling_alias_weights_from_float` |
| `SAMPLING.ALIAS_BUILD_FLOAT` | weights, scaled, threshold, alias, work; all dimensionless | `rm_sampling_alias_build_float` |
| `SAMPLING.EXPONENTIAL` | rate: 1/Q; rng: R; result: Q | `rm_sampling_exponential` |
| `SAMPLING.WEIBULL` | shape: dimensionless; scale: Q; rng: R; result: Q | `rm_sampling_weibull` |
| `SAMPLING.GUMBEL` | location, scale: Q; rng: R; result: Q | `rm_sampling_gumbel` |
| `SAMPLING.LOGISTIC` | location, scale: Q; rng: R; result: Q | `rm_sampling_logistic` |
| `SAMPLING.CAUCHY` | location, scale: Q; rng: R; result: Q | `rm_sampling_cauchy` |
| `SAMPLING.PARETO` | shape: dimensionless; scale: Q; rng: R; result: Q | `rm_sampling_pareto` |
| `SAMPLING.VON_MISES` | location: angle in radians; concentration: dimensionless, 0 to 1e15; rng: R; result: angle in radians in (-pi, pi] | `rm_sampling_von_mises` |
| `SAMPLING.STANDARD_NORMAL` | rng; all dimensionless; rng: R | `rm_sampling_standard_normal` |
| `SAMPLING.NORMAL` | mean, standard_deviation: Q; rng: R; result: Q | `rm_sampling_normal` |
| `SAMPLING.NORMAL_TAIL` | a, rng; all dimensionless; rng: R | `rm_sampling_normal_tail` |
| `SAMPLING.NORMAL_TRUNCATED` | lower, upper, rng; all dimensionless; rng: R | `rm_sampling_normal_truncated` |
| `SAMPLING.NORMAL_BETWEEN` | mean, std_dev, lower, upper: Q; rng: R; result: Q | `rm_sampling_normal_between` |
| `SAMPLING.CHOLESKY_LOWER` | covariance: Q²; n: dimensionless; lower: Q buffer | `rm_sampling_cholesky_lower` |
| `SAMPLING.MULTIVARIATE_NORMAL` | mean, lower, out: Q buffers; rng: R | `rm_sampling_multivariate_normal` |
| `SAMPLING.UNIT_SPHERE` | out, rng; all dimensionless; rng: R | `rm_sampling_unit_sphere` |
| `SAMPLING.UNIT_BALL` | out, rng; all dimensionless; rng: R | `rm_sampling_unit_ball` |
| `SAMPLING.GAMMA` | shape: dimensionless; scale: Q; rng: R; result: Q | `rm_sampling_gamma` |
| `SAMPLING.BETA` | a, b, rng; all dimensionless; rng: R | `rm_sampling_beta` |
| `SAMPLING.CHI_SQUARED` | degrees_of_freedom, rng; all dimensionless; rng: R | `rm_sampling_chi_squared` |
| `SAMPLING.STUDENT_T` | degrees_of_freedom, rng; all dimensionless; rng: R | `rm_sampling_student_t` |
| `SAMPLING.DIRICHLET` | alpha, out, rng; all dimensionless; rng: R | `rm_sampling_dirichlet` |
| `SAMPLING.FISHER_F` | d1, d2, rng; all dimensionless; rng: R | `rm_sampling_fisher_f` |
| `SAMPLING.POISSON` | mean, rng; all dimensionless; rng: R | `rm_sampling_poisson` |
| `SAMPLING.BINOMIAL` | n, p, rng; all dimensionless; rng: R | `rm_sampling_binomial` |
| `SAMPLING.BERNOULLI` | p, rng; all dimensionless; rng: R | `rm_sampling_bernoulli` |
| `SAMPLING.BERNOULLI_RATIO` | numerator, denominator, rng; all dimensionless; rng: R | `rm_sampling_bernoulli_ratio` |
| `SAMPLING.GEOMETRIC` | p, rng; all dimensionless; rng: R | `rm_sampling_geometric` |
| `SAMPLING.HYPERGEOMETRIC` | population, successes, draws, rng; all dimensionless; rng: R | `rm_sampling_hypergeometric` |
| `SAMPLING.MULTINOMIAL` | n, weights, out, rng; all dimensionless; rng: R | `rm_sampling_multinomial` |
| `SAMPLING.STRATIFIED` | out, rng; all dimensionless; rng: R | `rm_sampling_stratified` |
| `SAMPLING.LATIN_HYPERCUBE` | n, out, perm, rng; all dimensionless; rng: R | `rm_sampling_latin_hypercube` |
| `SAMPLING.LATIN_HYPERCUBE_CENTERED` | n, out, perm, rng; all dimensionless; rng: R | `rm_sampling_latin_hypercube_centered` |
| `SAMPLING.LATIN_HYPERCUBE_CENTRED` | Deprecated forwarding alias of `SAMPLING.LATIN_HYPERCUBE_CENTERED`; same arguments | `rm_sampling_latin_hypercube_centered` |
| `SAMPLING.JITTERED_GRID` | k, d, out, rng; all dimensionless; rng: R | `rm_sampling_jittered_grid` |
| `SAMPLING.CHOOSE_SORTED` | n, out, rng; all dimensionless; rng: R | `rm_sampling_choose_sorted` |
| `SAMPLING.RESERVOIR_OFFER` | items, seen, item, rng; all dimensionless; rng: R | `rm_sampling_reservoir_offer` |
| `SAMPLING.RESERVOIR_SKIP_START` | k, rng; all dimensionless; rng: R | `rm_sampling_reservoir_skip_start` |
| `SAMPLING.RESERVOIR_SKIP_NEXT` | k, w, rng; all dimensionless; rng: R | `rm_sampling_reservoir_skip_next` |
| `SAMPLING.WEIGHTED_RESERVOIR_OFFER` | items: identifiers; keys: inverse weight units; len: count; item: identifier; weight: caller weight units; rng: R | `rm_sampling_weighted_reservoir_offer` |

Buffer results: alias build returns total, thresholds, aliases, work; float
build inserts scaled weights after total. Float weight conversion returns lost
positive-weight count followed by scaled weights. Cholesky returns `lower`;
multivariate normal, unit sphere, unit ball, Dirichlet, multinomial, stratified,
Latin hypercube, jittered grid and choose-sorted return their output buffers.
Reservoir offer returns items then updated seen; weighted reservoir returns
items, keys, updated len. Skip-next returns updated w, skip count, slot.
Bernoulli functions return numeric 0 or 1. All other functions return a scalar.
Keep alias tables and totals together; retain reservoir state between calls.
Initialize `seen` and weighted `len` to zero for new reservoirs.

The adapter's enum numbers are interoperability constants, not worksheet
arguments: `xltypeNum=1`, `xltypeStr=2`, `xltypeErr=16`, `xltypeMulti=64`,
`xltypeInt=2048`, `xlbitXLFree=4096`, `xlbitDLLFree=16384`, `xlretSuccess=0`,
`xlerrValue=15`, `xlerrNum=36`, `xlSpecial=16384`, `xlFree=16384`,
`xlCoerce=16386`, `xlGetName=16393`, `xlfRegister=149`.
C error kinds are 0 success, 1 invalid input, 2 no value, 3 no convergence,
4 null pointer, 5 panic, 6 unknown error.

## Errors

`#NUM!` means invalid input or an unrepresentable result, including nonnumeric
cells inside a range or integers outside the adapter's range. `#VALUE!` covers
other failures, including exhausted random-word ranges, coercion failures,
allocation failures and rejection limits. No error details are exposed in a
worksheet cell. Supply more random cells when a range is exhausted.

## Example

Set each cell in A1:D1 to `=2^-1022`. Each supplies the IEEE bit pattern
`0x0010000000000000`. These fixed words demonstrate replay only; they are not
a source of independent random samples. Each formula starts at A1 again.
The harness prints three modules and one error; numeric formatting uses
`%.12g` (up to 12 significant digits).

<!-- expected output of the XLL harness example -->
```text
=SAMPLING.UNIFORM_OPEN(2^52) | 0.000244140625
=SAMPLING.EXPONENTIAL(2,A1:D1) | 6.10537848241e-05
=SAMPLING.BERNOULLI(0.75,A1:D1) | 1
=SAMPLING.EXPONENTIAL(-1,A1:D1) | #NUM!
```

## SAMPLING.VON_MISES

`=SAMPLING.VON_MISES(location, concentration, rng)` gives a random direction on a circle, as an angle in radians. Most angles fall near `location`. A larger `concentration` keeps them closer.

- `location`: any finite number, in radians.
- `concentration`: from 0 to 1e15, no unit.
- `rng`: a range of random words, as for the other functions.
- Result: an angle above -pi and at most pi.
- Errors: a bad `location` or `concentration` gives `#NUM!`. A range with too few words gives `#VALUE!`. The single-precision form of the C library is not offered in Excel, as for the other functions.

Example: `=SAMPLING.VON_MISES(0, -1, A1:D1)` gives `#NUM!`.

## Technical notes

### Build and gate

From the repository root, run `nice -n 10 tools/gate.sh`. It uses offline,
locked Cargo builds with two jobs and requires the tools and Rust targets listed
in the gate, including mingw-w64, `x86_64-pc-windows-gnu` and Wine.
The gate passes the reported native libraries to `x86_64-w64-mingw32-gcc`,
builds `excel-xll/src/xll.c` as a shared library, and links the test harness
against the same Rust static library. It uses `-static-libgcc` for both binaries.
`target/xll/harness.exe` is a test program.
The gate's final success line is `GATE GREEN`.

### The declarations

`excel-xll/src/xll_abi.h` contains original interoperability declarations based
on public Excel C API reference facts, recalled without reading source text.
No Microsoft SDK file is in the tree or fetched by the build. These declarations
use the repository's MIT OR Apache-2.0 licence; they are not an SDK redistribution.
No reference text or sample code is copied. No external document locator is
asserted here. The compile-time size checks pin `sizeof(XLOPER12)` to 32 bytes
and its `xltype` offset to 24 bytes for the supported 64-bit layout.

### Lint and tests

The gate compiles both the XLL and harness with GCC's `-std=c11 -O2`,
`-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow`,
`-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2`,
`-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`.
It runs clang-tidy with `excel-xll/.clang-tidy` for the MinGW target and cppcheck
with `--platform=win64 --enable=warning,style,performance,portability`,
`--error-exitcode=1 --inline-suppr --std=c11`.
Exceptions use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>` and must fit the fixed lint baseline.

The Wine harness checks all 45 registrations, valid and invalid UDF calls, and
fixture replay against C API results. The replay reports integer rows that
cannot be represented exactly within the adapter's input limits. The document
check in `excel-xll/tests/docs.c` checks that the table names every registered
Excel ID, invokes exported UDFs for the example, and reports the first differing
example line. A missing document, marker or fence fails the check.

The gate generates the C API comparison results and runs:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-sampling-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe 'target\xll\ricemath_sampling.xll' target/xll/fixture_results.tsv tests/fixtures
```

The dedicated Wine prefix is `target/xll/wine`; the DLL overrides disable
`mscoree` and `mshtml`. Wine tests the callback ABI without launching Excel.
The Excel install steps above are not part of these tests.
