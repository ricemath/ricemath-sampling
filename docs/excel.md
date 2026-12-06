# Excel Office.js add-in

## Status

The Office.js add-in is implemented in `excel/`. Nothing is published: no AppSource listing or npm package. The native Excel XLL chain follows this Office.js chain. This document covers the Office.js add-in only.

## Functions

Use the namespace `SAMPLING`, for example `=SAMPLING.EXPONENTIAL(2,A1:D1)`. All computations use double precision (`f64`); there are no `f32` Excel functions. The Rust function column names root exports from `ricemath_sampling`.

The caller supplies the random words; the add-in does not generate them. In the table, `rng: R` means a rectangular range of independent, dimensionless u64 words, each a whole number in `[0, 2^64)`, consumed row by row. Each formula starts reading its own range from the beginning. Supply enough words for rejection methods; a short range gives `#VALUE!`. The fixed words in the example are for replay, not a source for statistical work.

Excel numbers cannot represent every u64 word. Above `2^53`, only some integers are representable; conversion uses the actual numeric cell value. Integer results greater than `2^53` are returned as decimal digit text. This preserves the returned integer, but the input adapters accept numbers, so such text must not be treated as a lossless numeric input. Indices are zero-based. Other numeric inputs must meet the ranges below.

Input matrices are flattened row by row. Vector outputs spill as columns; compound records spill as one row in the order shown. Coordinates of point sets are returned in point-major order. The wasm wrapper limits lists to 16,777,216 slots; dimension products and output buffers must fit that limit. Units are those of the caller: locations, scales and samples share units; rates have inverse units; probabilities and shapes are dimensionless.

| Excel name | Arguments, units and ranges | Rust function | Result and layout |
|---|---|---|---|
| `SAMPLING.UNIFORM_OPEN` | `bits`: Dimensionless u64 word, whole number in [0, 2^64). | `uniform_open` | Dimensionless value from 2^-53 to 1 - 2^-53. |
| `SAMPLING.UNIFORM_FINE` | `rng`: R | `uniform_fine` | Dimensionless value in (0, 1), reaching the smallest normal f64. |
| `SAMPLING.UNIFORM_BELOW` | `n`: Dimensionless whole-number bound in [1, 2^64); `rng`: R | `uniform_below` | Dimensionless index in [0, n); large integers are digit text. |
| `SAMPLING.SHUFFLE` | `items`: Values with caller units, whole numbers in [0, 2^64), read row by row; may be empty; `rng`: R | `shuffle` | Column with the input units; large integers are digit text. |
| `SAMPLING.EXPONENTIAL` | `rate`: Events per unit of time. Finite, > 0; `rng`: R | `exponential` | Time in the unit of 1/rate, >= 0. |
| `SAMPLING.WEIBULL` | `shape`: Dimensionless. Finite, > 0; `scale`: Unit of the result. Finite, > 0; `rng`: R | `weibull` | Value in the unit of scale, >= 0. |
| `SAMPLING.GUMBEL` | `location`: Unit of the result, finite; `scale`: Unit of the result. Finite, > 0; `rng`: R | `gumbel` | Value in the unit of location. |
| `SAMPLING.LOGISTIC` | `location`: Unit of the result, finite; `scale`: Unit of the result. Finite, > 0; `rng`: R | `logistic` | Value in the unit of location. |
| `SAMPLING.CAUCHY` | `location`: Unit of the result, finite; `scale`: Unit of the result. Finite, > 0; `rng`: R | `cauchy` | Value in the unit of location. |
| `SAMPLING.PARETO` | `shape`: Dimensionless. Finite, > 0; `scale`: Unit of the result. Finite, > 0; `rng`: R | `pareto` | Value in the unit of scale, >= scale. |
| `SAMPLING.STANDARD_NORMAL` | `rng`: R | `standard_normal` | Dimensionless value. |
| `SAMPLING.NORMAL` | `mean`: Unit of the result, finite; `standard_deviation`: Unit of the result, finite and > 0; `rng`: R | `normal` | Value in the unit of mean. |
| `SAMPLING.NORMAL_TAIL` | `a`: Dimensionless cut, finite and > 0; `rng`: R | `normal_tail` | Dimensionless value >= a. |
| `SAMPLING.NORMAL_TRUNCATED` | `lower`: Dimensionless lower bound; `upper`: Dimensionless upper bound, above lower; `rng`: R | `normal_truncated` | Dimensionless value in [lower, upper]. |
| `SAMPLING.NORMAL_BETWEEN` | `mean`: Unit of the result, finite; `std_dev`: Unit of the result, finite and > 0; `lower`: Unit of the result; `upper`: Unit of the result, above lower; `rng`: R | `normal_between` | Value in the unit of mean, in [lower, upper]. |
| `SAMPLING.GAMMA` | `shape`: Dimensionless. Finite, > 0; `scale`: Unit of the result. Finite, > 0; `rng`: R | `gamma` | Value in the unit of scale, > 0. |
| `SAMPLING.BETA` | `a`: Dimensionless. Finite, > 0; `b`: Dimensionless. Finite, > 0; `rng`: R | `beta` | Dimensionless value in [0, 1]. |
| `SAMPLING.ALIAS_BUILD` | `weights`: Dimensionless whole numbers in [0, 2^64), read row by row; sum below 2^64. | `alias_build` | One row: total, then n thresholds, n aliases and n work entries (n = weight count). |
| `SAMPLING.ALIAS_SAMPLE` | `threshold`: Dimensionless whole numbers in [0, 2^64), one per weight, read row by row; `alias`: Dimensionless indices in [0, n), one per weight, read row by row; `total`: Dimensionless whole number in [1, 2^64), the weight total; `rng`: R | `alias_sample` | Dimensionless index in [0, n). |
| `SAMPLING.ALIAS_WEIGHTS_FROM_FLOAT` | `weights`: Dimensionless finite weights >= 0, read row by row. | `alias_weights_from_float` | One row: lost count, then the scaled whole-number weights (large ones as digit text). |
| `SAMPLING.ALIAS_BUILD_FLOAT` | `weights`: Dimensionless finite weights >= 0, read row by row. | `alias_build_float` | One row: total, n scaled weights, n thresholds, n aliases and n work entries. |
| `SAMPLING.CHOLESKY_LOWER` | `covariance`: Caller units squared, symmetric positive definite n by n, read row by row; `n`: Dimensionless whole number in [1, 2^32), the matrix order. | `cholesky_lower` | Column of n times n factor entries, row by row, in the unit of the input roots. |
| `SAMPLING.MULTIVARIATE_NORMAL` | `mean`: Caller units, finite means, read row by row; `lower`: Lower Cholesky factor, n by n, read row by row; `out`: Dimensionless whole number, the output length, normally n; `rng`: R | `multivariate_normal` | Column of sample values in the units of mean. |
| `SAMPLING.UNIT_SPHERE` | `out`: Dimensionless whole number, the dimension; `rng`: R | `unit_sphere` | Column of coordinates with squares that sum to 1. |
| `SAMPLING.UNIT_BALL` | `out`: Dimensionless whole number, the dimension; `rng`: R | `unit_ball` | Column of coordinates with squares that sum to at most 1. |
| `SAMPLING.CHI_SQUARED` | `degrees_of_freedom`: Dimensionless, finite and > 0; `rng`: R | `chi_squared` | Dimensionless sample >= 0. |
| `SAMPLING.STUDENT_T` | `degrees_of_freedom`: Dimensionless, finite and > 0; `rng`: R | `student_t` | Dimensionless sample. |
| `SAMPLING.DIRICHLET` | `alpha`: Dimensionless finite positive shapes, nonempty, read row by row; `rng`: R | `dirichlet` | Column of dimensionless proportions in [0, 1], summing to 1 up to rounding. |
| `SAMPLING.FISHER_F` | `d1`: Dimensionless numerator degrees of freedom, finite and > 0; `d2`: Dimensionless denominator degrees of freedom, finite and > 0; `rng`: R | `fisher_f` | Dimensionless sample >= 0. |
| `SAMPLING.POISSON` | `mean`: Dimensionless expected count, finite in [0, 2^53); `rng`: R | `poisson` | Dimensionless whole-number count; large integers are digit text. |
| `SAMPLING.BINOMIAL` | `n`: Dimensionless whole-number trial count in [0, 2^53); `p`: Dimensionless finite probability in [0, 1]; `rng`: R | `binomial` | Dimensionless count in [0, n]. |
| `SAMPLING.BERNOULLI` | `p`: Dimensionless finite probability in [0, 1]; `rng`: R | `bernoulli` | Dimensionless TRUE with probability p, otherwise FALSE. |
| `SAMPLING.BERNOULLI_RATIO` | `numerator`: Dimensionless whole number in [0, denominator]; `denominator`: Dimensionless whole number in [1, 2^64); `rng`: R | `bernoulli_ratio` | Dimensionless TRUE with probability numerator/denominator, otherwise FALSE. |
| `SAMPLING.GEOMETRIC` | `p`: Dimensionless finite probability in (0, 1]; `rng`: R | `geometric` | Dimensionless whole-number count >= 0; large integers are digit text. |
| `SAMPLING.HYPERGEOMETRIC` | `population`: Dimensionless whole number in [0, 2^32); `successes`: Dimensionless whole number in [0, population]; `draws`: Dimensionless whole number in [0, population]; `rng`: R | `hypergeometric` | Dimensionless whole-number marked count. |
| `SAMPLING.MULTINOMIAL` | `n`: Dimensionless whole-number trial count in [0, 2^53); `weights`: Dimensionless finite nonnegative weights, nonempty with finite positive sum, read row by row; `out`: Dimensionless whole-number output length, equal to the weight count; `rng`: R | `multinomial` | Column of dimensionless whole-number counts summing to n. |
| `SAMPLING.STRATIFIED` | `out`: Dimensionless whole-number output length in [1, 2^32); `rng`: R | `stratified` | Column of dimensionless samples in their respective strata of [0, 1). |
| `SAMPLING.LATIN_HYPERCUBE` | `n`: Dimensionless whole-number point count in [1, 2^32); `out`: Dimensionless whole-number output length, at least n and divisible by n; `rng`: R | `latin_hypercube` | Column of dimensionless coordinates in [0, 1), in point-major order. |
| `SAMPLING.LATIN_HYPERCUBE_CENTERED` | `n`: Dimensionless whole-number point count in [1, 2^32); `out`: Dimensionless whole-number output length, at least n and divisible by n; `rng`: R | `latin_hypercube_centered` | Column of dimensionless stratum midpoints in [0, 1), in point-major order. |
| `SAMPLING.JITTERED_GRID` | `k`: Dimensionless whole-number cells per axis in [1, 2^32); `d`: Dimensionless whole-number dimension in [1, 2^32); k^d times d must fit the wrapper; `rng`: R | `jittered_grid` | Column of k^d times d dimensionless coordinates in lexicographic cell order. |
| `SAMPLING.CHOOSE_SORTED` | `n`: Dimensionless whole-number population size in [0, 2^64); `out`: Dimensionless whole-number subset size in [0, n]; `rng`: R | `choose_sorted` | Column of distinct dimensionless indices in [0, n); large integers are digit text. |
| `SAMPLING.RESERVOIR_OFFER` | `items`: Caller-unit whole numbers in [0, 2^64), nonempty, read row by row; `seen`: Dimensionless whole-number prior offer count in [0, 2^64 - 1); `item`: Caller-unit whole-number identifier in [0, 2^64); `rng`: R | `reservoir_offer` | One row: updated items (caller units), then seen (dimensionless); large integers are digit text. |
| `SAMPLING.RESERVOIR_SKIP_START` | `k`: Dimensionless whole-number reservoir size in [1, 2^64); `rng`: R | `reservoir_skip_start` | Dimensionless starting weight exp(ln(U)/k). |
| `SAMPLING.RESERVOIR_SKIP_NEXT` | `k`: Dimensionless whole-number reservoir size in [1, 2^64); `w`: Dimensionless finite weight in (0, 1), preserved between calls; `rng`: R | `reservoir_skip_next` | One row: w, skip, slot, all dimensionless; large integers are digit text. |
| `SAMPLING.WEIGHTED_RESERVOIR_OFFER` | `items`: Caller-unit whole numbers in [0, 2^64), nonempty, read row by row; `keys`: Dimensionless keys, same length as items, read row by row; `len`: Dimensionless whole-number filled length in [0, items.length]; `item`: Caller-unit whole-number identifier in [0, 2^64); `weight`: Finite nonnegative relative weight, common units across offers; `rng`: R | `weighted_reservoir_offer` | One row: items (caller units), keys, len (dimensionless); large integers are digit text. |

## Errors

| Sampling error | Excel cell |
|---|---|
| `invalid_input` (including invalid integer cells) | `#NUM!` |
| `no_value` (a result cannot be represented) | `#NUM!` |
| `no_convergence` (round limit reached) | `#VALUE!` |
| `bad_call` (including exhausted random words) | `#VALUE!` |
| `null_pointer`, `panic`, `unknown_error` | `#VALUE!` |

Hover over an error cell to see its message: the core input field followed by `: ` and the reason, or just the reason if there is no field. For example, a negative exponential rate reports `rate: must be finite and positive`. The runtime constructs `CustomFunctions.Error` with this message. `#N/A` is available in the runtime's error factory but no current sampling error maps to it. Exceptions outside `SamplingError`, such as initialization failures, are rethrown rather than translated by the adapter.

## How it works

The manifest declares a long-lived shared runtime page, `excel/src/functions.html`. It loads Office.js and the compiled `register.js`. After `Office.onReady`, registration fetches the adjacent `sampling.wasm`, loads it through `wasm/js/sampling.js`, calls `setEngine`, installs the Office error factory and associates every function ID with its implementation.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from the JSDoc descriptions, argument documentation and signatures in `excel/src/functions.ts`. The manifest points Excel to that metadata and the `SAMPLING` namespace. `functions-json --check` detects stale generated metadata without changing it.

The TypeScript functions adapt cell numbers, booleans and ranges to the wasm wrapper and reshape its results. The sampling arithmetic stays in Rust, with transcendental operations through `libm`. The wrapper uses f64 slots and transports u64 values as raw bits; it does not recalculate samples in JavaScript. See [the WebAssembly interface](wasm.md) for the ABI and fixture replay. A wasm instance has shared call state: use one per thread and do not call the same instance concurrently.

## Build and sideload

These are **owner steps**, not sideload actions run by the gate. No upload, HTTPS service or online validation is performed by the gate.

1. Install the `wasm32-unknown-unknown` Rust target and the host JavaScript tools described below.
2. Build and copy the wasm module, then build the add-in:

   ```sh
   cargo build --offline --locked --release -j 2 --target wasm32-unknown-unknown -p ricemath-sampling-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_sampling_wasm.wasm target/wasm/sampling.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the HTTPS document root at `https://localhost:3000`, with a certificate trusted by the Excel host. Preserve the emitted `excel/` and `wasm/` paths. Check that `/excel/src/functions.html`, `/excel/generated/functions.json`, `/excel/src/register.js` and `/excel/src/sampling.wasm` are reachable.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/excel/manifest.xml`. The host must support the manifest's `CustomFunctionsRuntime` and `SharedRuntime` requirement sets. Enter formulas using `SAMPLING` and caller-provided ranges of random words.

The manifest's `https://localhost:3000` URLs are sideload placeholders, not a hosted service. The local manifest check requires that origin and the declared build resource paths. Before distribution, the owner must arrange hosting and review the manifest URLs and permissions. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` command is an additional owner check; it is not run by the gate and the local check does not replace it.

## Lint and tests

Install host tools once, outside the project (not in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that prefix for the gate and ESLint configuration. The add-in has no runtime npm dependency and `excel/package.json` is private. TypeScript is erasable and imports are rewritten to `.js` by the build.

Run the project gate with `nice -n 10 tools/gate.sh`. Its Excel steps are:

| Gate step | Check |
|---|---|
| `Excel: functions.json matches the JSDoc` | `node excel/tools/addin.mjs functions-json --check` |
| `Excel: tsc --strict --noEmit` | Check `excel/tsconfig.json` and every `excel/tests/*.test.ts`, with Node types from the host prefix. The docs test imports the example, so it is also type checked. |
| `Excel: eslint (typescript-eslint strict) and prettier --check` | Strict typed ESLint on `excel/src` and `excel/tests`; Prettier on all of `excel/`. |
| `Excel: manifest check` | `node excel/tools/addin.mjs check-manifest` checks local XML structure, version, namespace and resource paths. |
| `Excel: custom functions under Node over the wasm module` | `node --experimental-strip-types --test excel/tests/*.test.ts` with the module and native replay paths in the environment. No Excel host is needed. |
| `Excel: add-in build` | `node excel/tools/addin.mjs build target/excel/dist` compiles and copies resources, including the already-built wasm module. |

An ESLint exception must be on the smallest applicable line, with the syntax `// eslint-disable-next-line <rule> -- <reason>`. No unnamed or blanket exception is allowed. Keep every Excel file Prettier clean. The gate never runs `npm install`.

The Node tests cover dispatch, integer conversion, errors, spill layouts, fixture replay, generated metadata, manifest checks, registration and build resources. `excel/tests/docs.test.ts` checks every function ID, the document sections, the exact example source and the output line by line. Its mutation check proves that a changed output line fails with that line number. Each new test runs in under one minute.

After building wasm, run the documentation check alone:

```sh
RICEMATH_SAMPLING_WASM="$PWD/target/wasm/sampling.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

In a worksheet, set `A1:D1` to `2^63`, `2^62`, `2^61`, `2^60` (enter each as an Excel formula such as `=2^63`). Set `A3` to `=2^63`. The first four formulas show a uniform value, an exponential sample, a standard normal sample and a Boolean trial. The last two demonstrate an invalid rate and an insufficient word range. Numbers are displayed here with 12 significant digits; worksheet cell formatting may show fewer digits. The text after an error is its hover message.

Run the same adapters from Node 22 or later, passing the wasm path as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/sampling.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (12 significant digits); hover message
=SAMPLING.UNIFORM_OPEN(2^63) | 0.500000000000
=SAMPLING.EXPONENTIAL(2,A1:D1) | 0.980829253012
=SAMPLING.STANDARD_NORMAL(A1:D1) | 1.95537897976
=SAMPLING.BERNOULLI(0.75,A1:D1) | TRUE
=SAMPLING.EXPONENTIAL(-1,A1:D1) | #NUM!; rate: must be finite and positive
=SAMPLING.GAMMA(2,1,A3) | #VALUE!; invalid argument list
```

The checked source of `excel/examples/example.ts`:

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/sampling.js";
import { setEngine } from "../src/engine.ts";
import * as sampling from "../src/functions.ts";

export async function example(path: string): Promise<string> {
  setEngine(await load(await readFile(path)));
  // These powers of two are exact Excel numbers, used only to replay this example.
  const rng = [[2 ** 63, 2 ** 62, 2 ** 61, 2 ** 60]];
  const rows: [string, () => number | boolean][] = [
    ["=SAMPLING.UNIFORM_OPEN(2^63)", (): number => sampling.uniform_open(2 ** 63)],
    ["=SAMPLING.EXPONENTIAL(2,A1:D1)", (): number => sampling.exponential(2, rng)],
    ["=SAMPLING.STANDARD_NORMAL(A1:D1)", (): number => sampling.standard_normal(rng)],
    ["=SAMPLING.BERNOULLI(0.75,A1:D1)", (): boolean => sampling.bernoulli(0.75, rng)],
    ["=SAMPLING.EXPONENTIAL(-1,A1:D1)", (): number => sampling.exponential(-1, rng)],
    ["=SAMPLING.GAMMA(2,1,A3)", (): number => sampling.gamma(2, 1, [[2 ** 63]])],
  ];
  const lines = ["Formula | Cell value (12 significant digits); hover message"];
  for (const [formula, calculate] of rows) {
    try {
      const value = calculate();
      const display =
        typeof value === "boolean" ? (value ? "TRUE" : "FALSE") : value.toPrecision(12);
      lines.push(`${formula} | ${display}`);
    } catch (error) {
      if (!(error instanceof Error) || !("code" in error) || typeof error.code !== "string") {
        throw error;
      }
      lines.push(`${formula} | ${error.code}; ${error.message}`);
    }
  }
  return lines.join("\n") + "\n";
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const path = process.argv[2];
  if (!path) throw new Error("Pass the path of ricemath_sampling_wasm.wasm as the first argument");
  process.stdout.write(await example(path));
}
```

| `SAMPLING.LATIN_HYPERCUBE_CENTRED` | Deprecated forwarding alias of `SAMPLING.LATIN_HYPERCUBE_CENTERED`; same arguments | `latin_hypercube_centered` | Same column of midpoints. |

`SAMPLING.LATIN_HYPERCUBE_CENTRED` is a deprecated forwarding alias of
`SAMPLING.LATIN_HYPERCUBE_CENTERED`. Existing worksheets retain the same arguments,
column shape, errors, and sample bits. The old entry point carries `@deprecated`
and its custom function description identifies the replacement.
