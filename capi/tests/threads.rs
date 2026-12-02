//! Concurrent fixture calls with independent sources match the sequential results.
#![cfg(test)]
use core::{ffi::c_void, ptr};
use ricemath_sampling::{self as core_api, RandomSource};
use ricemath_sampling_capi::*;

#[derive(Debug)]
struct Source {
    state: u64,
    calls: usize,
}
impl RandomSource for Source {
    fn next_u64(&mut self) -> u64 {
        self.calls += 1;
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
unsafe extern "C" fn splitmix(ctx: *mut c_void) -> u64 {
    // SAFETY: the context is an exclusive, live Source for the duration of the call.
    unsafe { &mut *ctx.cast::<Source>() }.next_u64()
}
fn detail(mark: bool) -> RmSamplingErrorDetail {
    RmSamplingErrorDetail {
        code: i32::from(mark),
        set: u32::from(mark),
        expected: u64::from(mark),
        found: u64::from(mark),
        index: u64::from(mark),
        expected_value: f64::from(u32::from(mark)),
        found_value: f64::from(u32::from(mark)),
        field: [core::ffi::c_char::from(mark); 32],
        reason: [core::ffi::c_char::from(mark); 128],
    }
}
fn same_detail(a: &RmSamplingErrorDetail, b: &RmSamplingErrorDetail) -> bool {
    a == b
        && a.expected_value.to_bits() == b.expected_value.to_bits()
        && a.found_value.to_bits() == b.found_value.to_bits()
}
fn parse<T: core::str::FromStr>(text: &str) -> T
where
    T::Err: core::fmt::Debug,
{
    text.parse().unwrap()
}
fn part(variant: &str, prefix: char) -> Option<u64> {
    variant
        .split('/')
        .find_map(|p| p.strip_prefix(prefix)?.parse().ok())
}
#[derive(Debug)]
struct Row {
    function: &'static str,
    variant: &'static str,
    args: Vec<&'static str>,
    error: &'static str,
    narrow: bool,
}
#[derive(Debug)]
struct Sample {
    code: i32,
    bits: Vec<u64>,
    state: u64,
    detail: RmSamplingErrorDetail,
}
impl Sample {
    fn same(&self, other: &Self) -> bool {
        self.code == other.code
            && self.bits == other.bits
            && self.state == other.state
            && same_detail(&self.detail, &other.detail)
    }
}
macro_rules! record {
    ($samples:ident, $source:ident, $d:ident, $call:expr, $bits:expr) => {{
        let mut $d = detail(true);
        // SAFETY: each call has live, disjoint buffers, detail and its own callback source.
        let code = unsafe { $call };
        if code == 0 {
            assert!(same_detail(&$d, &detail(false)));
        }
        $samples.push(Sample {
            code,
            bits: $bits,
            state: $source.state,
            detail: $d,
        });
        code == 0
    }};
}
macro_rules! float_rows {
    ($row:ident, $source:ident, $samples:ident, $t:ty, $normal:ident, $gamma:ident, $pareto:ident) => {{
        let a: Vec<$t> = $row.args.iter().map(|s| parse(s)).collect();
        for _ in 0..=part($row.variant, 'i').unwrap_or(0) {
            let mut out: $t = -123.0;
            let ctx = ptr::from_mut(&mut $source).cast();
            if !record!(
                $samples,
                $source,
                d,
                match $row.function {
                    "normal" => $normal(a[0], a[1], Some(splitmix), ctx, &mut out, &mut d),
                    "gamma" => $gamma(a[0], a[1], Some(splitmix), ctx, &mut out, &mut d),
                    "pareto" => $pareto(a[0], a[1], Some(splitmix), ctx, &mut out, &mut d),
                    _ => unreachable!(),
                },
                vec![u64::from(out.to_bits())]
            ) {
                break;
            }
        }
    }};
}
macro_rules! weighted_rows {
    ($row:ident, $source:ident, $samples:ident, $t:ty, $offer:ident) => {{
        let k = usize::try_from(part($row.variant, 'k').unwrap()).unwrap();
        let (mut items, mut keys, mut len) = (vec![0; k], vec![<$t>::from(0.0_f32); k], 0);
        for (i, weight) in $row.args.iter().enumerate() {
            let ctx = ptr::from_mut(&mut $source).cast();
            if !record!(
                $samples,
                $source,
                d,
                $offer(
                    items.as_mut_ptr(),
                    k,
                    keys.as_mut_ptr(),
                    k,
                    &mut len,
                    u64::try_from(i).unwrap(),
                    parse(weight),
                    Some(splitmix),
                    ctx,
                    &mut d
                ),
                items
                    .iter()
                    .copied()
                    .chain(keys.iter().map(|x| u64::from(x.to_bits())))
                    .chain([u64::try_from(len).unwrap()])
                    .collect()
            ) {
                break;
            }
        }
    }};
}
#[rustfmt::skip]
fn run(row: &Row) -> Vec<Sample> {
    let mut source = Source { state: part(row.variant, 's').unwrap_or(0), calls: 0 };
    let mut samples = Vec::new();
    match row.function {
        "normal" | "gamma" | "pareto" => {
            if row.narrow { float_rows!(row, source, samples, f32, rm_sampling_normal_f32, rm_sampling_gamma_f32, rm_sampling_pareto_f32); }
            else { float_rows!(row, source, samples, f64, rm_sampling_normal, rm_sampling_gamma, rm_sampling_pareto); }
        }
        "weighted_reservoir_offer" => {
            if row.variant.starts_with("f32/") { weighted_rows!(row, source, samples, f32, rm_sampling_weighted_reservoir_offer_f32); }
            else { weighted_rows!(row, source, samples, f64, rm_sampling_weighted_reservoir_offer); }
        }
        "alias_sample" => {
            let weights: Vec<u64> = row.args.iter().map(|s| parse(s)).collect();
            let n = weights.len();
            let (mut threshold, mut alias, mut work) = (vec![0; n], vec![0; n], vec![0; n]);
            let total = core_api::alias_build(&weights, &mut threshold, &mut alias, &mut work).unwrap();
            for _ in 0..=part(row.variant, 'i').unwrap_or(0) {
                let mut out = 123_usize;
                let ctx = ptr::from_mut(&mut source).cast();
                if !record!(samples, source, d, rm_sampling_alias_sample(threshold.as_ptr(), n, alias.as_ptr(), n, total, Some(splitmix), ctx, &mut out, &mut d), vec![u64::try_from(out).unwrap()]) { break; }
            }
        }
        _ => unreachable!(),
    }
    assert_eq!(samples.last().unwrap().code != 0, row.error != "-", "{row:?}");
    samples
}
#[test]
fn independent_sources_across_threads() {
    let mut rows = Vec::new();
    for (text, narrow) in [
        (include_str!("../../tests/fixtures/values.tsv"), false),
        (include_str!("../../tests/fixtures/values_f32.tsv"), true),
        (include_str!("../../tests/fixtures/integers.tsv"), false),
    ] {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|&c| c == name).unwrap();
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            let function = fields[col("function")];
            if ![
                "normal",
                "gamma",
                "pareto",
                "alias_sample",
                "weighted_reservoir_offer",
            ]
            .contains(&function)
            {
                continue;
            }
            rows.push(Row {
                function,
                variant: fields[col("variant")],
                args: fields[col("args")].split(',').collect(),
                error: fields[col("error")],
                narrow,
            });
        }
    }
    assert!(
        rows.iter()
            .any(|r| r.function == "normal" && r.error.starts_with("InvalidInput:"))
    );
    assert!(
        rows.iter()
            .any(|r| r.function == "pareto" && r.error == "NoValue")
    );
    let expected: Vec<_> = rows.iter().map(run).collect();
    std::thread::scope(|scope| {
        for thread in 0..4 {
            let (rows, expected) = (&rows, &expected);
            scope.spawn(move || {
                for _ in 0..3 {
                    for offset in 0..rows.len() {
                        let index = (offset + thread * rows.len() / 4) % rows.len();
                        let actual = run(&rows[index]);
                        assert_eq!(actual.len(), expected[index].len());
                        for (actual, expected) in actual.iter().zip(&expected[index]) {
                            assert!(
                                actual.same(expected),
                                "thread {thread} {:?}: {actual:?} != {expected:?}",
                                rows[index]
                            );
                        }
                    }
                }
            });
        }
    });
    println!(
        "thread rows: {}; sequential C calls: {}; concurrent C calls: {}",
        rows.len(),
        expected.iter().map(Vec::len).sum::<usize>(),
        12 * expected.iter().map(Vec::len).sum::<usize>()
    );
}
