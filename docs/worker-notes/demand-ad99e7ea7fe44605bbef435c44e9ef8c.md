Plan: native example wasm/examples/fixture_results.rs replays every fixture row through `call` and prints R lines; wasm/tests/replay.mjs compares the module; check-types.mjs checks names; gate step; docs section.
Words of a row: SplitMix64(seed) stream; for sample index i the earlier calls are skipped by finding the least word count that does not give BadCall.
Read lib.rs, sampling.js/.d.ts, tests/common, fixture headers. Not yet read: multinomial, reservoir_skip, weighted_reservoir_offer closures.
Next: write the example, the two scripts, the gate step, the docs; run tools/gate.sh.
