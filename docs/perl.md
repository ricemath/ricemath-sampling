# Perl binding

## Status

`perl/` contains `Math::RiceMath::Sampling` version 0.1.1. It is not on CPAN.
The distribution can be built locally; nothing is uploaded by the gate.

## Why this route

FFI::Platypus calls the same shared C library used by C callers. Perl handles
arguments, callbacks and buffers; Rust computes the samples. The binding contains
no sampling formulas and supplies no random generator. FFI::Platypus 2.00 or later
is its only runtime dependency outside the Perl standard library.

## Setup

Use Perl 5.20 or later with 64-bit unsigned integers, FFI::Platypus 2.00 or later,
and the host C library. From the repository root:

```sh
nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-sampling-capi
perl -I perl/lib perl/examples/example.pl
```

The loader tries `RICEMATH_SAMPLING_LIB` first, then the repository build at
`target/release/libricemath_sampling_capi.so` (`.dylib` on macOS). Set the variable
before loading the module to select a library, for example:

```sh
RICEMATH_SAMPLING_LIB="$PWD/target/release/libricemath_sampling_capi.so" perl -I perl/lib perl/examples/example.pl
```

For a local Perl installation, run `perl Makefile.PL`, `make`, `make test` and
`make install` inside the `perl/` directory of a separate repository copy.
Repository tests also use the sibling documents and fixtures. Set
`RICEMATH_SAMPLING_LIB` to the shared library's absolute path for installed
modules. The Perl tarball does not contain or build the C library. Match its
architecture to the Perl process.

## API

Import selected functions with `use Math::RiceMath::Sampling qw(normal);`.
Nothing is exported by default. Each row lists both names explicitly: base
functions use f64, and `_f32` functions round float arguments and buffer elements
to f32 and return them as Perl numbers. Integer-only twins call the same C
function. `shuffle` calls C `shuffle_u64`.

`rng` is a code reference returning one unsigned 64-bit word per call, or an array
reference of words consumed from the front. Supply uniform random bits from your
own source; Perl `rand` alone does not supply a full-width word. An exhausted
array or a callback exception is rethrown after C returns. The binding packs
numeric arguments into their C types; callers must provide values in range.
See [the C API](c-api.md) for domains, buffer lengths and integer widths.

Arrays below are array references, allocated to their required lengths before
the call. Read-only inputs remain unchanged; output and work arrays are copied
into C buffers and copied back in place. `seen`, `len` and `w` are scalar
references (for example `\$seen`), not array references. Buffer-only functions
return `undef`. `reservoir_skip_next` returns `(skip, slot)` in list context and
also updates `w`; call it as `my ($skip, $slot) = reservoir_skip_next($k, \$w, $rng)`.
Bernoulli results are integer 0 or 1.

| Functions | Arguments | Result / updates |
|---|---|---|
| `uniform_open`, `uniform_open_f32` | `bits` | Perl number |
| `uniform_fine`, `uniform_fine_f32` | `rng` | Perl number |
| `uniform_below`, `uniform_below_f32` | `n, rng` | integer |
| `shuffle`, `shuffle_f32` | `items, rng` | `undef`; updates items |
| `alias_build`, `alias_build_f32` | `weights, threshold, alias, work` | integer; updates threshold, alias, work |
| `alias_sample`, `alias_sample_f32` | `threshold, alias, total, rng` | integer |
| `alias_weights_from_float`, `alias_weights_from_float_f32` | `weights, scaled` | integer; updates scaled |
| `alias_build_float`, `alias_build_float_f32` | `weights, scaled, threshold, alias, work` | integer; updates scaled, threshold, alias, work |
| `exponential`, `exponential_f32` | `rate, rng` | Perl number |
| `weibull`, `weibull_f32` | `shape, scale, rng` | Perl number |
| `gumbel`, `gumbel_f32` | `location, scale, rng` | Perl number |
| `logistic`, `logistic_f32` | `location, scale, rng` | Perl number |
| `cauchy`, `cauchy_f32` | `location, scale, rng` | Perl number |
| `pareto`, `pareto_f32` | `shape, scale, rng` | Perl number |
| `standard_normal`, `standard_normal_f32` | `rng` | Perl number |
| `normal`, `normal_f32` | `mean, standard_deviation, rng` | Perl number |
| `normal_tail`, `normal_tail_f32` | `a, rng` | Perl number |
| `normal_truncated`, `normal_truncated_f32` | `lower, upper, rng` | Perl number |
| `normal_between`, `normal_between_f32` | `mean, std_dev, lower, upper, rng` | Perl number |
| `cholesky_lower`, `cholesky_lower_f32` | `covariance, n, lower` | `undef`; updates lower |
| `multivariate_normal`, `multivariate_normal_f32` | `mean, lower, out, rng` | `undef`; updates out |
| `unit_sphere`, `unit_sphere_f32` | `out, rng` | `undef`; updates out |
| `unit_ball`, `unit_ball_f32` | `out, rng` | `undef`; updates out |
| `gamma`, `gamma_f32` | `shape, scale, rng` | Perl number |
| `beta`, `beta_f32` | `a, b, rng` | Perl number |
| `chi_squared`, `chi_squared_f32` | `degrees_of_freedom, rng` | Perl number |
| `student_t`, `student_t_f32` | `degrees_of_freedom, rng` | Perl number |
| `dirichlet`, `dirichlet_f32` | `alpha, out, rng` | `undef`; updates out |
| `fisher_f`, `fisher_f_f32` | `d1, d2, rng` | Perl number |
| `poisson`, `poisson_f32` | `mean, rng` | integer |
| `binomial`, `binomial_f32` | `n, p, rng` | integer |
| `bernoulli`, `bernoulli_f32` | `p, rng` | integer |
| `bernoulli_ratio`, `bernoulli_ratio_f32` | `numerator, denominator, rng` | integer |
| `geometric`, `geometric_f32` | `p, rng` | integer |
| `hypergeometric`, `hypergeometric_f32` | `population, successes, draws, rng` | integer |
| `multinomial`, `multinomial_f32` | `n, weights, out, rng` | `undef`; updates out |
| `stratified`, `stratified_f32` | `out, rng` | `undef`; updates out |
| `latin_hypercube`, `latin_hypercube_f32` | `n, out, perm, rng` | `undef`; updates out, perm |
| `latin_hypercube_centered`, `latin_hypercube_centered_f32` | `n, out, perm, rng` | `undef`; updates out, perm |
| `jittered_grid`, `jittered_grid_f32` | `k, d, out, rng` | `undef`; updates out |
| `choose_sorted`, `choose_sorted_f32` | `n, out, rng` | `undef`; updates out |
| `reservoir_offer`, `reservoir_offer_f32` | `items, seen, item, rng` | `undef`; updates items, seen |
| `reservoir_skip_start`, `reservoir_skip_start_f32` | `k, rng` | Perl number |
| `reservoir_skip_next`, `reservoir_skip_next_f32` | `k, w, rng` | `(skip, slot)` in list context; updates w |
| `weighted_reservoir_offer`, `weighted_reservoir_offer_f32` | `items, keys, len, item, weight, rng` | `undef`; updates items, keys, len |

## Errors

C errors throw objects derived from `Math::RiceMath::Sampling::Error`. Catch
with `eval`, save `$@` immediately, and use `->isa` as in the example below.
The subclasses in that namespace are `InvalidInput`, `NoValue`, `NoConvergence`,
`NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`.

Objects stringify to a message and expose `status` (C code), `kind`, `kind_name`,
`field`, `reason` and `position` (zero-based C argument position, or `undef`).
The accessors `expected`, `found`, `index`, `expected_value` and `found_value`
return values only when the C detail marks them as present; otherwise `undef`.
A missing library throws `LibraryNotFound` with the tried paths in its reason.
Wrong argument counts and random-source failures are plain Perl exceptions,
so test for an object before calling `->isa`. See [C errors](c-api.md) for the
status encoding and error detail contract. Buffer updates are copied back even
when a C call reports an error; do not assume rollback.

The C library stores no state between calls. Keep callbacks and mutable buffers
separate for concurrent calls, and use one random source per thread.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -Iperl/lib -c` for every Perl source, plus `podchecker` for modules.
  Syntax checks need neither FFI::Platypus nor the C library; running the example
  needs both.
- `perlcritic --profile perl/.perlcriticrc` at severity 3 when installed.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source when installed.
- Build the release C library and Rust fixture-result stream, then
  `prove -I perl/lib -r perl/t` when FFI::Platypus and Test2::V0 are installed.

Test2::V0 is a test dependency only. A lint exception must use the exact form
`## no critic (Policy::Name) -- reason`, with a named policy and a specific reason.
The gate checks that form. The gate ends with `GATE GREEN` on success.

`perl/t/20-docs.t` runs the example, compares every output line with the marked
block below, checks the Perl block against the script, and checks every name in
`@EXPORT_OK`. `perl/t/21-dist.t` copies the manifest files into a temporary
directory outside the checkout, then runs `perl Makefile.PL`, `make distcheck`
and `make dist`. It checks that a nonempty tarball was made and removes the
temporary directory automatically. It skips with a reason if `make` is absent.
No MakeMaker files or tarballs are left in the source tree.

## Example

This example uses fixed words for repeatable output, not a production random
source. It calls the uniform, inversion, normal, Bernoulli and stratified modules,
then catches an invalid rate. Run `perl -I perl/lib perl/examples/example.pl`
from the repository root after building the C library.

```perl
package main;

use 5.020;
use strict;
use warnings;
use Carp qw(croak);

# Load at runtime so a syntax check needs no FFI dependency or shared library.
require Math::RiceMath::Sampling;
Math::RiceMath::Sampling->import(qw(uniform_open exponential normal bernoulli stratified));

# Fixed words make this example repeatable; use a uniform random-bit source in applications.
my $rng = sub { return 1 << 63 };
printf "uniform: %.6f\n",     uniform_open( 1 << 63 );
printf "exponential: %.6f\n", exponential( 2, $rng );
printf "normal: %.6f\n",      normal( 10, 2, $rng );
printf "bernoulli: %d\n",     bernoulli( 0.25, $rng );
my @strata = (0) x 4;
stratified( \@strata, $rng );
printf "stratified: %s\n", join q{ }, map { sprintf '%.6f', $_ } @strata;

my $success = eval { exponential( -1, $rng ); 1 };
if ( !$success ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Sampling::Error::InvalidInput');
    printf "error: %s (%s)\n", $error->kind_name, $error->field;
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
uniform: 0.500000
exponential: 0.490415
normal: 13.910758
bernoulli: 0
stratified: 0.125000 0.375000 0.625000 0.875000
error: invalid_input (rate)
```

`latin_hypercube_centered` and `latin_hypercube_centered_f32` are canonical.
`latin_hypercube_centred` and `latin_hypercube_centred_f32` are deprecated
forwarding aliases of the corresponding centered functions.
