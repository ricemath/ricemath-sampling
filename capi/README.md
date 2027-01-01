# C library

The C99 API uses caller-owned buffers and a caller-supplied random source.
See [the C guide](../docs/c-api.md) for declarations, errors and checked examples.

## Number types

The plain functions use `double`; `_f32` uses `float`. For example,
`rm_sampling_uniform_open_f32(0, &out, NULL)` gives `0.000000059604644775390625`.
The two float-weight alias operations also accept `_i64` arrays of `int64_t` and
`_ratio` arrays of `rm_ratio { int64_t num; int64_t den; }`.
For `{1, 3}`, `_i64` gives scaled weights `{2305843009213693952, 6917529027641081856}`
and discarded count `0`; `_ratio` with `{{1, 1}, {3, 1}}` gives the same output.
They take caller-owned `double` scratch with one element per weight; no memory is allocated.
A zero denominator, short scratch, or integer 9007199254740993 gives an error.
C silently changes `int64_t` to `double` above 2^53, so use `_i64` to detect loss.
An `int32_t` enters `_i64` without loss. Integer outputs retain their existing types.
The other samplers have no ratio or integer form in the index; Rust batch helpers
have no C binding. Existing `_f32` forms are preserved, including array inputs.
