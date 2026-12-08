# @ricemath/sampling

JavaScript wrapper of the ricemath sampling WebAssembly module: normal, exponential, gamma, beta and
other random numbers, alias tables, reservoir and Latin hypercube sampling, with bit-identical results
on every platform. You bring the random words (64-bit `BigInt` values); the module computes everything.

## Install

```sh
npm install @ricemath/sampling
```

Node 22 or later, or a browser with WebAssembly.

## Example (Node)

```js
import { load } from '@ricemath/sampling';

// With no argument, load() reads the sampling.wasm file of the package.
const m = await load();
// Random words from your own generator (here: three fixed words).
const words = [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn];
const x = m.f64.normal(0, 1, words);
console.log(m.version, x);
```

`load(bytes)` with an `ArrayBuffer`, a typed array or a `WebAssembly.Module` also works.

## Documentation

All functions, the module interface and the error codes:
[docs/wasm.md](https://github.com/ricemath/ricemath-sampling-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
