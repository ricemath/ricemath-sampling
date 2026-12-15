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
| uniform_open_batch | 64 | 9.42 ns | 7.06 ns | 1.52 ns |
| stratified_batch | 64 | 8.60 ns | 10.85 ns | 3.81 ns |
| uniform_open_batch | 1000 | 9.78 ns | 9.57 ns | 2.02 ns |
| stratified_batch | 1000 | 10.04 ns | 10.94 ns | 3.81 ns |
| uniform_open_batch | 100000 | 9.41 ns | 10.29 ns | 2.48 ns |
| stratified_batch | 100000 | 11.56 ns | 10.45 ns | 2.90 ns |

## Notes

- The SIMD kernel is 2.8 to 4.8 times faster than the scalar kernel on this processor.
- The gain of `stratified_batch` is smaller than that of `uniform_open_batch`. It is about 2.8 to 3.6 times.
- For `uniform_open_batch`, the gain at 100,000 elements is smaller than at 1,000.
- For `stratified_batch`, the largest measured gain is at 100,000 elements.
- The scalar batch path can be faster or slower than the loop. Timings vary between runs.
- The ARM64 (NEON) kernel was not measured here.
