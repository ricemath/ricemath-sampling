# Benchmarks of the batch functions

The batch functions are `uniform_open_batch` and `stratified_batch`. Each result has the same bits as the single function.

## Setup

- Processor family: Intel Xeon E5 v4 (Broadwell, AVX2). The kernel that ran was `avx2`.
- Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.
- Type: `f64`. Times are nanoseconds for one element. Each value is the best of 5 rounds.
- Inputs and output storage are allocated before timing. Each call consumes the same input words.
- Each timed call exposes its output to `black_box`. Input barriers apply to the whole slice.
- Each round processes 20 million elements, rounded down to a whole number of calls.
- Columns: a loop over the single function, the batch function with the scalar kernel, and the batch function with the SIMD kernel.

## Command

```
nice -n 10 cargo bench --features simd --bench batch --offline --locked -j 2
```

## Results

| function | elements | scalar loop | batch, scalar kernel | batch, simd kernel |
| --- | --- | --- | --- | --- |
| uniform_open_batch | 64 | 10.45 ns | 8.26 ns | 1.93 ns |
| stratified_batch | 64 | 8.00 ns | 8.24 ns | 2.21 ns |
| uniform_open_batch | 1000 | 7.99 ns | 7.95 ns | 1.21 ns |
| stratified_batch | 1000 | 8.71 ns | 8.03 ns | 2.61 ns |
| uniform_open_batch | 100000 | 7.99 ns | 7.96 ns | 1.95 ns |
| stratified_batch | 100000 | 11.25 ns | 10.53 ns | 3.97 ns |

## Notes

- The SIMD kernel is 2 to 6 times faster than the scalar kernel on this processor.
- The gain of `stratified_batch` is smaller than that of `uniform_open_batch`. It is about 2 to 4 times.
- At 100,000 elements the gain is smaller than at 1,000. The memory traffic is larger there.
- The batch function with the scalar kernel is not faster than the loop. It has the same speed, within noise.
- The ARM64 (NEON) kernel was not measured here.
