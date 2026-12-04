# MATLAB and Octave functions

## Status

The `ricemath.sampling` namespace calls the C library through one MEX gateway.
It is not published; no Octave repository or MATLAB File Exchange upload is made.
The Octave package includes a compiled MEX file for the host that built it.
Rebuild for a different platform, architecture or Octave ABI.

## Build with Octave

Run from the repository root with Rust, Python 3, Octave 8 or newer and its
`mkoctfile` development tools installed. These are the gate's host build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-sampling-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sampling_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sampling_mex.mex
```

In Octave, still from the repository root:

```octave
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_sampling_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-sampling');
```

`build_pkg(out_dir, mex_file)` returns the absolute path to
`ricemath-sampling-0.1.0.tar.gz`. Choose an output directory outside the checkout.
The builder checks the version against `Cargo.toml`, stages the source helper,
generated namespace, MEX, DESCRIPTION, an INDEX from the generator's `--list`,
and both licences. Staging is removed on return or failure. The completed tarball
stays in `out_dir`. Python 3 is needed to build the package, not to use it.
`pkg load ricemath-sampling` makes the installed namespace available in a new session.
Use `pkg uninstall ricemath-sampling` to remove it.

## Build with MATLAB

Build the same Rust static library first. On a Linux host with a configured MATLAB
C compiler, run this at the MATLAB prompt from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_sampling_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_sampling_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Use the host's static-library name and system linker options on other platforms.
The gate runs Octave only: no MATLAB licence is available. MATLAB compilation and
`checkcode` are owner steps (D54). The Octave package builder and `%!test` runner
are Octave tools; MATLAB users add the source and generated directories directly.

## API

All calls below use the prefix `ricemath.sampling.`. `words` is a caller-supplied
`uint64` vector in draw order, consumed from its start on each call. No generator
or persistent random state is supplied. A repeated fixed word is suitable only
for demonstrations, not for random sampling. Supply enough words for rejection
loops; exhausted words throw `ricemath:sampling:words` in either output form.

Real numeric arguments use `double` by default. Any `single` argument selects the
C `_f32` variant when one exists. The optional `precision` argument of
`uniform_open`, `uniform_fine`, `standard_normal`, and `reservoir_skip_start` is
`'double'` (default) or `'single'`. Integer-only functions share a C export between
precisions. Real outputs follow the selected precision; integer outputs keep
their integer type. Use `uint64` inputs to preserve all 64 bits, rather than a
rounded double. Scalar operations broadcast scalar arguments to one common array
shape; non-scalar shapes must agree. Array evaluation consumes words in column
order. Slice operations accept full real vectors and return column vectors.
Indices, aliases and slots retain zero-based C indexing.

In the C column below, `rm_sampling_` is implicit; `/ _f32` means the base export
and the export with `_f32` appended. The arguments column lists the MATLAB
arguments in order; bracketed arguments are optional. The results column lists
all normal outputs in order, before the optional final `err`.

| Function | C export suffix | MATLAB arguments | Results |
|---|---|---|---|
| `alias_build` | `alias_build` | `weights` | threshold (uint64), alias (uint32), out (uint64 total) |
| `alias_build_float` | `alias_build_float / _f32` | `weights` | scaled (uint64), threshold (uint64), alias (uint32), out (uint64 total) |
| `alias_sample` | `alias_sample` | `threshold, alias, total, words` | out (uint64) |
| `alias_weights_from_float` | `alias_weights_from_float / _f32` | `weights` | scaled (uint64), out (uint32 lost flag) |
| `bernoulli` | `bernoulli / _f32` | `p, words` | out (int32, 0 or 1) |
| `bernoulli_ratio` | `bernoulli_ratio` | `numerator, denominator, words` | out (int32, 0 or 1) |
| `beta` | `beta / _f32` | `a, b, words` | out (real) |
| `binomial` | `binomial / _f32` | `n, p, words` | out (uint64) |
| `cauchy` | `cauchy / _f32` | `location, scale, words` | out (real) |
| `chi_squared` | `chi_squared / _f32` | `degrees_of_freedom, words` | out (real) |
| `cholesky_lower` | `cholesky_lower / _f32` | `covariance, n, [count]` | lower (real) |
| `choose_sorted` | `choose_sorted` | `n, count, words` | out (uint64) |
| `dirichlet` | `dirichlet / _f32` | `alpha, words` | out (real) |
| `exponential` | `exponential / _f32` | `rate, words` | out (real) |
| `fisher_f` | `fisher_f / _f32` | `d1, d2, words` | out (real) |
| `gamma` | `gamma / _f32` | `shape, scale, words` | out (real) |
| `geometric` | `geometric / _f32` | `p, words` | out (uint64) |
| `gumbel` | `gumbel / _f32` | `location, scale, words` | out (real) |
| `hypergeometric` | `hypergeometric` | `population, successes, draws, words` | out (uint64) |
| `jittered_grid` | `jittered_grid / _f32` | `k, d, words` | out (real) |
| `latin_hypercube` | `latin_hypercube / _f32` | `n, d, words` | out (real) |
| `latin_hypercube_centred` | `latin_hypercube_centred / _f32` | `n, d, words` | out (real) |
| `logistic` | `logistic / _f32` | `location, scale, words` | out (real) |
| `multinomial` | `multinomial / _f32` | `n, weights, words, [count]` | out (uint64) |
| `multivariate_normal` | `multivariate_normal / _f32` | `mean, lower, words, [count]` | out (real) |
| `normal` | `normal / _f32` | `mean, standard_deviation, words` | out (real) |
| `normal_between` | `normal_between / _f32` | `mean, std_dev, lower, upper, words` | out (real) |
| `normal_tail` | `normal_tail / _f32` | `a, words` | out (real) |
| `normal_truncated` | `normal_truncated / _f32` | `lower, upper, words` | out (real) |
| `pareto` | `pareto / _f32` | `shape, scale, words` | out (real) |
| `poisson` | `poisson / _f32` | `mean, words` | out (uint64) |
| `reservoir_offer` | `reservoir_offer` | `items, seen, item, words` | items (uint64), seen (uint64) |
| `reservoir_skip_next` | `reservoir_skip_next / _f32` | `k, w, words` | out (uint64 skip), slot (uint64), w (real) |
| `reservoir_skip_start` | `reservoir_skip_start / _f32` | `k, words, [precision]` | out (real) |
| `shuffle` | `shuffle_u64` | `items, words` | items (uint64) |
| `standard_normal` | `standard_normal / _f32` | `words, [precision]` | out (real) |
| `stratified` | `stratified / _f32` | `count, words` | out (real) |
| `student_t` | `student_t / _f32` | `degrees_of_freedom, words` | out (real) |
| `uniform_below` | `uniform_below` | `n, words` | out (uint64) |
| `uniform_fine` | `uniform_fine / _f32` | `words, [precision]` | out (real) |
| `uniform_open` | `uniform_open / _f32` | `bits, [precision]` | out (real) |
| `unit_ball` | `unit_ball / _f32` | `count, words` | out (real) |
| `unit_sphere` | `unit_sphere / _f32` | `count, words` | out (real) |
| `version` | `version` | `none` | text (char) |
| `weibull` | `weibull / _f32` | `shape, scale, words` | out (real) |
| `weighted_reservoir_offer` | `weighted_reservoir_offer / _f32` | `items, keys, len, item, weight, words` | items (uint64), keys (real), len (uint64) |

For `cholesky_lower`, optional `count` defaults to `n*n`; covariance and lower
use flattened row-major C matrix order, not MATLAB matrix storage order.
For `multivariate_normal`, it defaults to `numel(mean)`; for `multinomial`, to
`numel(weights)`. `latin_hypercube` and `latin_hypercube_centred` return `n*d`
values with an internal permutation buffer. `jittered_grid` returns `k^d*d`
values. `stratified`, `unit_sphere`, `unit_ball` and `choose_sorted` allocate
`count` output elements. All parameter ranges and buffer preconditions are those
of [the C API](c-api.md); the wrapper allocates the C work buffers internally.

### Error forms

`out = ricemath.sampling.exponential(rate, words)` throws on C failure.
`[out, err] = ricemath.sampling.exponential(rate, words)` returns `out=[]` and an
error struct instead. Success returns `err=[]`. For multiple normal outputs,
request `err` after **all** results: `[threshold, alias, total, err] =
ricemath.sampling.alias_build(weights)`. All result arrays are empty on C error.
`version()` returns only its text and has no error output.

Thrown C identifiers are `ricemath:sampling:invalid_input`,
`ricemath:sampling:no_value`, `ricemath:sampling:no_convergence`,
`ricemath:sampling:null_pointer`, `ricemath:sampling:panic`, and
`ricemath:sampling:unknown_error`. Gateway argument and shape checks throw
`ricemath:sampling:invalid_input`; invalid or insufficient words throw
`ricemath:sampling:words`. Gateway failures still throw with `err` requested.
The internal dispatcher also uses `ricemath:sampling:unknown_function`.

| Error field | Meaning |
|---|---|
| `status` | Complete C status, kind plus encoded C argument position |
| `kind_name` | C kind name, such as `invalid_input` |
| `argument_position` | Zero-based C position, or -1 when none applies |
| `field` | Core parameter name, possibly empty |
| `reason` | Copied C detail text |
| `message` | Rust Display form constructed from kind, field and reason |
| `set` | uint32 mask of available numeric details |
| `expected`, `found`, `index` | uint64 fields, present only if their mask bits are set |
| `expected_value`, `found_value` | double fields, present only if their mask bits are set |

The current C library writes `set=0`, so no numeric detail fields are present.
Each call owns its buffers and details; no error state is retained between calls.

## Bits

The gateway calls the C/Rust methods and does not recompute samples. Equal input
precision, argument bits, buffers and ordered random words give equal result
bits. All transcendental calculations stay in the Rust core through `libm`.
Matching seeds alone does not establish equality: the caller must also match the
source algorithm and draw order. Single precision can change branches and the
number of words consumed. See [the C API](c-api.md) for the common bit contract.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. The MATLAB steps check:

- `python3 -I tools/matlab/gen_mex.py --check` for generated wrappers and tables.
- `mh_style`, `mh_lint`, and `mh_metric --ci` over `matlab/` (or `--brief` where
  the installed tool has no `--ci` flag).
- The gateway C with GCC warnings and analyzer, clang-tidy and cppcheck.
- MEX compilation and every `matlab/tests/test_*.m` through `run_tests()`.
- Native fixture replay with the same result bits, status and error details,
  including both precisions, via `RICEMATH_SAMPLING_RESULTS`.
- `test_docs.m`: exact script and printed output, a changed-line rejection and
  every public name from `--list` in this document.
- `test_pkg.m`: build, local install, load, a call and uninstall in a temporary
  prefix and package list in a fresh Octave process, with directory cleanup.

MATLAB lint exceptions use only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. The test suite uses Octave `%!test` blocks;
new documentation and package tests complete in under one minute.

## Example

The complete script is [matlab/examples/example.m](../matlab/examples/example.m).
Each call starts at the beginning of the demonstration word vector.

```matlab
% Typical calls with caller-supplied words; these fixed words are for demonstration only.
% Copyright (c) 2026 Kevin J. Rice
word = bitor(bitshift(uint64(hex2dec('81234567')), 32), uint64(hex2dec('89abcdef')));
words = repmat(word, 128, 1);
fprintf('uniform: %.12g\n', ricemath.sampling.uniform_open(words(1)));
fprintf('exponential: %.12g\n', ricemath.sampling.exponential(2, words));
fprintf('normal: %.12g\n', ricemath.sampling.normal(1, 2, words));
fprintf('beta single: %.12g\n', ricemath.sampling.beta(single(2), single(3), words));
fprintf('subset: %.12g %.12g\n', ricemath.sampling.choose_sorted(10, 2, words));
[value, err] = ricemath.sampling.exponential(-1, uint64([]));
fprintf('error: %s (%s), empty=%d\n', err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
uniform: 0.504444444444
exponential: 0.488935335486
normal: 0.34755587875
beta single: 0.371160179377
subset: 4 5
error: invalid_input (rate), empty=1
```
