//! Benchmark of the batch functions. Run: `cargo bench --features simd --bench batch`.
//! It prints one Markdown table row per function and size (nanoseconds per element).
use core::hint::black_box;
use ricemath_sampling::batch::{
    batch_kernel, stratified_batch, uniform_open_batch, with_scalar_kernel,
};
use ricemath_sampling::{RandomSource, stratified, uniform_open};
use std::io::Write;
use std::time::Instant;

struct Words<'a>(&'a [u64], usize);
impl RandomSource for Words<'_> {
    fn next_u64(&mut self) -> u64 {
        let w = self.0.get(self.1).copied().unwrap_or(0);
        self.1 += 1;
        w
    }
}

fn words(n: usize) -> Vec<u64> {
    let mut s = 1_u64;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            s
        })
        .collect()
}

/// Nanoseconds per element of `f`: the best of 5 rounds of `reps` calls.
fn time(n: usize, reps: usize, mut f: impl FnMut()) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        for _ in 0..reps {
            f();
        }
        let total = u32::try_from(reps * n).map_or(f64::MAX, f64::from);
        best = best.min(t.elapsed().as_secs_f64() * 1e9 / total);
    }
    best
}

fn main() {
    // `cargo bench` passes `--bench`. Any other start (`cargo test --all-targets`) is a quick check.
    let full = std::env::args().any(|a| a == "--bench");
    let mut out = std::io::stdout();
    let _ = writeln!(out, "kernel: {}", batch_kernel());
    let _ = writeln!(
        out,
        "| function | elements | scalar loop | batch, scalar kernel | batch, simd kernel |"
    );
    let _ = writeln!(out, "| --- | --- | --- | --- | --- |");
    for n in [64_usize, 1_000, 100_000] {
        let reps = if full {
            (20_000_000 / n).min(4_000_000)
        } else {
            1
        };
        let w = words(n);
        let mut o = vec![0.0_f64; n];

        let l = time(n, reps, || {
            for (x, &word) in o.iter_mut().zip(black_box(&w)) {
                *x = uniform_open::<f64>(word);
            }
            black_box(&o);
        });
        let s = with_scalar_kernel(|| {
            time(n, reps, || {
                assert!(uniform_open_batch(black_box(&w), &mut o).is_ok());
                black_box(&o);
            })
        });
        let v = time(n, reps, || {
            assert!(uniform_open_batch(black_box(&w), &mut o).is_ok());
            black_box(&o);
        });
        let _ = writeln!(
            out,
            "| uniform_open_batch | {n} | {l:.2} ns | {s:.2} ns | {v:.2} ns |"
        );

        let l = time(n, reps, || {
            assert!(stratified::<f64, _>(&mut o, &mut Words(black_box(&w), 0)).is_ok());
            black_box(&o);
        });
        let s = with_scalar_kernel(|| {
            time(n, reps, || {
                assert!(stratified_batch(black_box(&w), &mut o).is_ok());
                black_box(&o);
            })
        });
        let v = time(n, reps, || {
            assert!(stratified_batch(black_box(&w), &mut o).is_ok());
            black_box(&o);
        });
        let _ = writeln!(
            out,
            "| stratified_batch | {n} | {l:.2} ns | {s:.2} ns | {v:.2} ns |"
        );
    }
}
