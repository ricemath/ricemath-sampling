# WebAssembly module and JavaScript wrapper

## Status

| Part | Scope | Status |
|---|---|---|
| 1 | Module ABI, uniform, alias, inversion and normal calls | Implemented |
| 2 | Remaining numbered calls | Implemented |
| 3 | JavaScript wrapper and BigInt conversion | done |
| 4 | Gate integration, types and fixture replay | done |
| 5 | Wrapper documentation and example | done |

## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-sampling-wasm`. The artifact is `target/wasm32-unknown-unknown/release/ricemath_sampling_wasm.wasm`. The module has no imports. Instantiate it with `{}` and use its exported `memory`. The module calls the Rust core directly and uses the C library's error encoding.

| Export | Arguments | Result |
|---|---|---|
| `rm_sampling_wasm_args` | count: u32 | Argument address: u32, zero if count exceeds 16777216 |
| `rm_sampling_wasm_call` | function: u32 | Status: i32; f64 computation |
| `rm_sampling_wasm_call_f32` | function: u32 | Status: i32; float arguments rounded to f32 |
| `rm_sampling_wasm_result_ptr` | none | Result address: u32 |
| `rm_sampling_wasm_result_len` | none | Result slot count: u32 |
| `rm_sampling_wasm_error_ptr` | none | Detail record address: u32 |
| `rm_sampling_wasm_function_count` | none | 45 |
| `rm_sampling_wasm_function_name` | function: u32 | NUL-terminated UTF-8 name address; zero for unknown number |
| `rm_sampling_wasm_status_name` | status: i32 | NUL-terminated UTF-8 status name address |
| `rm_sampling_wasm_version` | none | NUL-terminated UTF-8 version address |

Call order: allocate arguments, obtain a fresh memory view, fill slots, call the chosen precision export, then obtain fresh views for results and details. Allocation or calling may grow memory and invalidate previous views. Results and details remain valid until the next allocation or call. Argument allocation zeroes slots and clears results and errors. State is local to the current thread; an instance on a single thread has one shared call state.

Every argument and result slot is an eight-byte little-endian f64. Floating results of f32 computation are widened to f64. `U` denotes a u64 transported as raw f64 bits, including NaN patterns: use DataView BigUint64 access, never numeric conversion or a NaN-canonicalizing operation. Counts, u32 indices and alias entries are numeric f64. `R` is the remaining list of caller-supplied random u64 words encoded as `U`; unused words are allowed. Missing words return 100 if the core would otherwise succeed. `[x]` means a numeric count prefix followed by that many slots. Bare `x...` consumes the rest of the argument list. No list may exceed 16777216 slots. Output buffers are allocated by the module. Scratch buffers are initialized to zero.

Status is 0 on success, the C error code on a core error, or 100 (`bad_call`) for malformed arguments, unsupported function numbers or excessive lists. Core codes encode kind in the low byte and the one-based C argument position in higher bytes; appended functions use their Rust argument positions. See [C error details](c-api.md). Every failed call clears results; success clears the detail record.

The error record is the C library's `RmSamplingErrorDetail`, 208 bytes: `code: i32` at 0, `set: u32` at 4, `expected: u64` at 8, `found: u64` at 16, `index: u64` at 24, `expected_value: f64` at 32, `found_value: f64` at 40, `field: char[32]` at 48, `reason: char[128]` at 80. Strings are NUL-terminated. Number fields and `set` are zero; `field` names the core argument on an input error.

Numbers 0–26 follow the logical C exports (one number per f64/f32 pair). Numbers 27–44 append functions absent from the C library, in root module order. The table lists the complete registry. Unknown numbers return 100.

| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | standard_normal | R | sample |
| 1 | normal | mean, standard_deviation, R | sample |
| 2 | normal_tail | a, R | sample |
| 3 | exponential | rate, R | sample |
| 4 | weibull | shape, scale, R | sample |
| 5 | gumbel | location, scale, R | sample |
| 6 | logistic | location, scale, R | sample |
| 7 | cauchy | location, scale, R | sample |
| 8 | pareto | shape, scale, R | sample |
| 9 | gamma | shape, scale, R | sample |
| 10 | beta | a, b, R | sample |
| 11 | chi_squared | degrees_of_freedom, R | sample |
| 12 | student_t | degrees_of_freedom, R | sample |
| 13 | uniform_fine | R | sample |
| 14 | uniform_open | bits: U | sample |
| 15 | bernoulli | p, R | 0 or 1 |
| 16 | geometric | p, R | failures: U |
| 17 | bernoulli_ratio | numerator: U, denominator: U, R | 0 or 1 |
| 18 | uniform_below | n: U, R | sample: U |
| 19 | shuffle | [items: U], R | items: U... |
| 20 | choose_sorted | n: U, output count, R | sorted: U... |
| 21 | reservoir_offer | [items: U], seen: U, item: U, R | items: U..., seen: U |
| 22 | weighted_reservoir_offer | [items: U], [keys], len, item: U, weight, R | items: U..., keys..., len |
| 23 | alias_build | weights: U... | total: U, threshold: U..., alias..., work... |
| 24 | alias_sample | [threshold: U], [alias], total: U, R | index |
| 25 | stratified | output count, R | sample vector... |
| 26 | latin_hypercube | n, output count, R | point-major sample vector... |
| 27 | alias_weights_from_float | weights... | lost count, scaled: U... |
| 28 | alias_build_float | weights... | total: U, scaled: U..., threshold: U..., alias..., work... |
| 29 | poisson | mean, R | sample: U |
| 30 | binomial | n: U, p, R | sample: U |
| 31 | hypergeometric | population: U, successes: U, draws: U, R | sample: U |
| 32 | multinomial | n: U, [weights], output count, R | counts: U... |
| 33 | dirichlet | [alpha], R | sample vector... |
| 34 | fisher_f | d1, d2, R | sample |
| 35 | normal_truncated | lower, upper, R | sample |
| 36 | normal_between | mean, std_dev, lower, upper, R | sample |
| 37 | cholesky_lower | [covariance], n | lower... (n × n, row-major) |
| 38 | multivariate_normal | [mean], [lower], output count, R | sample vector... |
| 39 | unit_sphere | output count, R | sample vector... |
| 40 | unit_ball | output count, R | sample vector... |
| 41 | latin_hypercube_centered | n, output count, R | point-major sample vector... |
| 42 | jittered_grid | k, d, R | k^d × d sample vector... |
| 43 | reservoir_skip_start | k: U, R | w |
| 44 | reservoir_skip_next | k: U, w, R | w, skip: U, slot: U |
| 45 | von_mises | location, concentration, R | sample |

Alias output arrays each have the input weight count. Multivariate factors use row-major order. No call in this part returns a Rust result struct.

Native tests in `wasm/src/lib.rs` compare all 23 calls with the direct core for both precisions, check core error details, reject malformed calls and verify C export order.

## Von Mises directions

`vonMises(location, concentration, words)` (function 45) gives one random direction on a circle. `location` is the preferred angle in radians and must be finite. `concentration` has no unit; it must be finite, at least 0 and at most 1e15. Concentration 0 gives any direction with equal chance. The result is an angle in radians above -pi and at most pi. Each try uses two words. An input outside its range throws a `SamplingError` with code `invalid_input` before any word is used. If the words give no accepted try in 10000 tries, or the list of words ends, the call throws. The function has the same bits as the Rust function. The check `wasm/tests/von-mises.mjs` compares the mean of cos with `tests/fixtures/von_mises.tsv` within 5 standard errors and tests invalid input.

```js
const angle = m.f64.vonMises(0.0, 2.0, words); // a number in radians
```

## JavaScript wrapper

`wasm/js/sampling.js` is an ES module for Node 22 and browsers. It has no import, no network access and no dependency; the declarations are in `wasm/js/sampling.d.ts`. The wrapper computes nothing: every number comes from the module.

Exports:

- `STATUS`: frozen object with the C kinds (`OK` 0 to `UNKNOWN_ERROR` 6) and `BAD_CALL: 100`.
- `SamplingError extends Error`: fields `status` (full code), `code` (kind name, for example `invalid_input`), `input` (the `field` of the detail record) and `reason`.
- `load()` with no argument loads `sampling.wasm` next to `sampling.js` (the npm package @ricemath/sampling ships it; `wasm/build-npm.sh` builds it and copies it there): Node reads the file, a browser fetches it.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It resolves to `{ version, exports, functionNames, f64, f32 }`. A function number is the index of its name in `functionNames`.

`f64` and `f32` call the f64 and f32 exports. Each has `call(name, args)` and one camelCase member per function. `args` of `call` is the flat slot list: numbers for f64 slots, BigInt for `U` slots. A member takes the arguments of the table above in order; a counted list `[x]` is one array (the count prefix is added), `x...` is one array, and `R` is an array of BigInt words. Memory views are made after each export call. An unknown name, a wrong argument type or count throws status 100 without a call. A failed call throws `SamplingError`. Integer results are BigInt. A function with several results returns a frozen object: `aliasBuild` gives `total`, `threshold`, `alias`, `work`; `aliasBuildFloat` adds `scaled`; `aliasWeightsFromFloat` gives `lost`, `scaled`; `reservoirOffer` gives `items`, `seen`; `weightedReservoirOffer` gives `items`, `keys`, `len`; `reservoirSkipNext` gives `w`, `skip`, `slot`. Other results are a number, a BigInt or a frozen array.

| Member | Function | Member | Function |
|---|---|---|---|
| `standardNormal` | standard_normal | `aliasSample` | alias_sample |
| `normal` | normal | `stratified` | stratified |
| `normalTail` | normal_tail | `latinHypercube` | latin_hypercube |
| `exponential` … `pareto` | same name | `aliasWeightsFromFloat` | alias_weights_from_float |
| `gamma`, `beta` | same name | `aliasBuildFloat` | alias_build_float |
| `chiSquared` | chi_squared | `poisson`, `binomial`, `hypergeometric`, `multinomial`, `dirichlet` | same name |
| `studentT` | student_t | `fisherF` | fisher_f |
| `uniformFine` | uniform_fine | `normalTruncated` | normal_truncated |
| `uniformOpen` | uniform_open | `normalBetween` | normal_between |
| `bernoulli`, `geometric` | same name | `choleskyLower` | cholesky_lower |
| `bernoulliRatio` | bernoulli_ratio | `multivariateNormal` | multivariate_normal |
| `uniformBelow` | uniform_below | `unitSphere`, `unitBall` | unit_sphere, unit_ball |
| `shuffle` | shuffle | `latinHypercubeCentered` | latin_hypercube_centered |
| `chooseSorted` | choose_sorted | `jitteredGrid` | jittered_grid |
| `reservoirOffer` | reservoir_offer | `reservoirSkipStart` | reservoir_skip_start |
| `weightedReservoirOffer` | weighted_reservoir_offer | `reservoirSkipNext` | reservoir_skip_next |
| `aliasBuild` | alias_build | `vonMises` | von_mises |

```js
import { readFile } from 'node:fs/promises';
import { load, SamplingError } from './sampling.js';

const m = await load(await readFile('ricemath_sampling_wasm.wasm'));
console.log(m.version, m.f64.uniformBelow(10n, [0x9e3779b97f4a7c15n]));
try {
  m.f64.exponential(-1, [1n]);
} catch (e) {
  if (e instanceof SamplingError) console.log(e.status, e.code, e.input);
}
```

## Install from npm

```sh
npm install @ricemath/sampling
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/sampling. The package source is in https://github.com/ricemath/ricemath-sampling.

## Build

The owner installs the target once: `rustup target add wasm32-unknown-unknown`. Then build the module:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-sampling-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_sampling_wasm.wasm`.

## Use from Node

Node 22 or later. Read the `.wasm` file, pass the bytes to `load` from `wasm/js/sampling.js`, and call the members of `f64` or `f32`. The code under the table above shows the calls. `wasm/js/example.mjs` takes the path of the `.wasm` file as its first argument:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_sampling_wasm.wasm
```

## npm package

`wasm/js/` is the npm package @ricemath/sampling (`npm install @ricemath/sampling`). The package holds
`sampling.js`, `sampling.d.ts`, `sampling.wasm`, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` and
`NOTICE`; with it, `load()` needs no argument. `wasm/build-npm.sh` builds the module and copies it and
the licence files into `wasm/js/` (git-ignored; a built `.wasm` file is never committed). Then
`node --test wasm/tests/package.mjs` packs the folder with `npm pack`, installs the tarball offline into
a temporary folder, and compares a result of `load()` and of `load(bytes)` with the recorded fixture
results. The workflow `.github/workflows/npm.yml` publishes on a tag `npm-v*` with npm trusted
publishing (OIDC, `id-token: write`); it uses no token secret.

## Rules

- Use one instance per thread. An instance has one shared call state and is not safe for concurrent calls.
- The module has no imports: instantiate it with `{}`.
- `f32` members round every float argument to f32 and widen the result; `f64` members compute in f64.
- A list may have at most 16777216 slots; a longer list gives status 100.
- A panic in the module is a `WebAssembly.RuntimeError`, not a `SamplingError`. Do not reuse the instance after it.
- The package in `wasm/js/` is private and is not published.

## Example

The gate runs `wasm/js/example.mjs` and compares its output with the block below.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2, 46 functions
standardNormal 1.6004459762362668
exponential 0.46402251474585177
uniformBelow "6n"
gamma 4.704250117917177
normal f32 1.6004458665847778
error status=257 code=invalid_input input=rate reason=must be finite and positive
```

## Tests and proof of equal bits

The gate step `WebAssembly: module builds; types check and fixture replay under Node` runs when `node` and the target `wasm32-unknown-unknown` are installed. Otherwise it prints `SKIPPED:` and the gate goes on.

1. It builds the module and copies it to `target/wasm/sampling.wasm`.
2. `wasm/tests/check-types.mjs` compares the value exports of `sampling.js` with `Object.keys` of the imported module and with `sampling.d.ts`. `Functions` must equal the members of `f64` and `f32`. `package.json` must be private with no dependencies. It prints `types check:`.
3. `wasm/examples/fixture_results.rs` runs every fixture row through the native `call` and writes one `R` line per row, then `END <count>`. The words of a row come from the SplitMix64 stream of its seed. A row without an error must give `Ok`, a row with an error the error of its column. A `BadCall` is a failure.
4. `wasm/tests/replay.mjs` makes the same calls on the module and compares status, result bits (NaN by bits) and detail field. It prints at most 20 differences, and fails when the count differs from `END` or a function number has no line. It prints `wasm replay: <n> fixture rows with equal bits`.

If a result differs only in WebAssembly, change no fixture: correct `wasm/src/lib.rs` or `wasm/js/sampling.js`.

The replay covers 7,293 rows from all 18 fixture files, including overflow errors,
zero-valued random sources and grids that need more than 1,024 random words. Latin hypercube
fixtures specify rows and dimensions; the replay passes their product as the ABI
output length. It advances the stream before a sequential overflow row.

For function 37 (`cholesky_lower`), an optional output-length slot after `n` lets
replay exercise invalid output lengths. Omitting it keeps the default `n * n`.
The Rust test `replay_output_tests::cholesky_optional_output_length_replays_invalid_lower`
checks both forms and the invalid-length error for both precisions.

The WebAssembly replay also checks the 32-bit target's integer bounds: stratified
and Latin hypercube validation uses checked `u32` conversion instead of computing
`2^32` in `usize`, which overflows on wasm32 and rejects valid inputs.

`latinHypercubeCentred` is a deprecated forwarding alias of
`latinHypercubeCentered` in both `f64` and `f32`; its TypeScript and JavaScript
declarations carry `@deprecated`. The generic `call` also accepts the deprecated
alias `latin_hypercube_centred` and forwards it to `latin_hypercube_centered`.
Function number 41 and all result bits are unchanged.
