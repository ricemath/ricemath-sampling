//! Native replay of the fixture rows through `call`; prints one `R` line per row and `END <count>`.
//!
//! Line: `R <type> <function> <case> <arguments> <results> <status> <field>`. Arguments and
//! results are lists of 16 hex digits (`to_bits`), `-` when empty. The words of a row come from
//! the `SplitMix64` stream of the seed `s<seed>` of its case. For the sample `i<index>` the
//! earlier calls are skipped: the words of a call are the least number that does not give
//! `BadCall`. A row without an error must give `Ok`, a row with an error the error of its
//! column; any other result is a failure (stderr, exit 1).
use core::fmt::Write as _;
use ricemath_sampling_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write as _;
use std::process::ExitCode;

const CAP: usize = 8192;
const FILES: [(&str, bool); 18] = [
    (include_str!("../../tests/fixtures/integers.tsv"), false),
    (include_str!("../../tests/fixtures/values.tsv"), false),
    (include_str!("../../tests/fixtures/values_f32.tsv"), true),
    (include_str!("../../tests/data/alias_float.tsv"), false),
    (include_str!("../../tests/data/dirichlet.tsv"), false),
    (include_str!("../../tests/data/dirichlet_f32.tsv"), true),
    (include_str!("../../tests/data/hypergeometric.tsv"), false),
    (include_str!("../../tests/data/multinomial.tsv"), false),
    (
        include_str!("../../tests/data/multivariate_normal.tsv"),
        false,
    ),
    (
        include_str!("../../tests/data/multivariate_normal_f32.tsv"),
        true,
    ),
    (include_str!("../../tests/data/normal_truncated.tsv"), false),
    (
        include_str!("../../tests/data/normal_truncated_f32.tsv"),
        true,
    ),
    (include_str!("../../tests/data/poisson_binomial.tsv"), false),
    (include_str!("../../tests/data/reservoir_skip.tsv"), false),
    (include_str!("../../tests/data/sphere.tsv"), false),
    (include_str!("../../tests/data/sphere_f32.tsv"), true),
    (include_str!("../../tests/data/stratified_grid.tsv"), false),
    (
        include_str!("../../tests/data/stratified_grid_f32.tsv"),
        true,
    ),
];

struct Rec {
    args: Vec<f64>,
    out: Vec<f64>,
    status: i32,
    field: String,
}

fn run(f32m: bool, n: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if f32m {
        call::<f32>(n, args, out)
    } else {
        call::<f64>(n, args, out)
    }
}

fn rec(f32m: bool, n: u32, args: Vec<f64>) -> (Rec, bool) {
    let mut out = Vec::new();
    let r = run(f32m, n, &args, &mut out);
    let bad = matches!(r, Err(Fault::BadCall(_)));
    let (status, field) = match r {
        Ok(()) => (0, String::new()),
        Err(Fault::BadCall(_)) => (100, String::new()),
        Err(Fault::Core(f)) => {
            let d = f.detail();
            (
                d.code,
                d.field
                    .iter()
                    .take_while(|c| **c != 0)
                    .map(|c| char::from(c.to_ne_bytes()[0]))
                    .collect(),
            )
        }
    };
    (
        Rec {
            args,
            out,
            status,
            field,
        },
        bad,
    )
}

/// Words of one case and the position after the earlier calls.
struct Chain {
    f32m: bool,
    /// The row expects an error: a core error is then the wanted result of a call.
    error: bool,
    words: Vec<f64>,
    at: usize,
}

impl Chain {
    fn new(f32m: bool, seed: u64) -> Self {
        let mut s = seed;
        let words = (0..8192)
            .map(|_| {
                s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = s;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                f64::from_bits(z ^ (z >> 31))
            })
            .collect();
        Self {
            f32m,
            error: false,
            words,
            at: 0,
        }
    }
    /// One call with the least number of words; the words are consumed.
    fn next(&mut self, n: u32, prefix: &[f64]) -> Result<Rec, String> {
        let attempt = |k| {
            let mut args = prefix.to_vec();
            args.extend(self.words.iter().skip(self.at).take(k));
            rec(self.f32m, n, args)
        };
        let mut high = 0;
        loop {
            let (r, bad) = attempt(high);
            if !bad && (r.status == 0 || self.error) {
                break;
            }
            if high == CAP {
                return Err(format!(
                    "function {n}: no word count up to {CAP} gives a call"
                ));
            }
            high = (high.max(1) * 2).min(CAP);
        }
        let mut low = 0;
        while low < high {
            let mid = low + (high - low) / 2;
            let (r, bad) = attempt(mid);
            if !bad && (r.status == 0 || self.error) {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        let r = attempt(high).0;
        self.at += high;
        Ok(r)
    }

    /// One error call at the current stream position, including zero-source exhaustion.
    fn fixed(&self, n: u32, prefix: &[f64]) -> Rec {
        let mut args = prefix.to_vec();
        let count = if self.words.iter().all(|v| v.to_bits() == 0) {
            CAP
        } else {
            64
        };
        args.extend(self.words.iter().skip(self.at).take(count));
        rec(self.f32m, n, args).0
    }
}

fn floats(s: &str) -> Result<Vec<f64>, String> {
    if s == "-" || s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',')
        .map(|v| v.parse::<f64>().map_err(|e| format!("{s}: {e}")))
        .collect()
}
fn bits(s: &str) -> Result<f64, String> {
    s.parse::<u64>()
        .map(f64::from_bits)
        .map_err(|e| format!("{s}: {e}"))
}
fn ints(s: &str) -> Result<Vec<f64>, String> {
    if s == "-" || s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',').map(bits).collect()
}
fn seg(variant: &str, tag: char) -> Option<u64> {
    variant
        .split('/')
        .filter_map(|p| p.strip_prefix(tag)?.parse::<u64>().ok())
        .next_back()
}
fn lens(a: &[f64]) -> Vec<f64> {
    let mut v = vec![num(a.len())];
    v.extend_from_slice(a);
    v
}
fn at<'a>(f: &[&'a str], i: usize) -> Result<&'a str, String> {
    f.get(i).copied().ok_or_else(|| format!("short row {f:?}"))
}
fn num(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Prefix of the call and whether the sample `i<index>` repeats it, for the simple functions.
fn simple(name: &str, variant: &str, a: &str) -> Result<Option<(Vec<f64>, bool)>, String> {
    Ok(match name {
        "standard_normal" | "normal" | "normal_tail" | "exponential" | "weibull" | "gumbel"
        | "logistic" | "cauchy" | "pareto" | "gamma" | "beta" | "chi_squared" | "student_t"
        | "fisher_f" | "normal_truncated" | "normal_between" | "uniform_fine" | "bernoulli"
        | "geometric" | "poisson" => Some((floats(a)?, true)),
        "uniform_below" | "bernoulli_ratio" | "hypergeometric" => Some((ints(a)?, true)),
        "reservoir_skip_start" => Some((vec![bits(a.split(',').next().ok_or("no k")?)?], false)),
        "binomial" => {
            let (n, p) = a.split_once(',').ok_or("binomial args")?;
            Some((
                vec![bits(n)?, p.parse::<f64>().map_err(|e| e.to_string())?],
                true,
            ))
        }
        "latin_hypercube" | "latin_hypercube_centered" | "latin_hypercube_centred" => {
            let p = floats(a)?;
            let [n, d] = p.as_slice() else {
                return Err("Latin hypercube args".to_string());
            };
            Some((vec![*n, n * d], false))
        }
        "stratified" | "jittered_grid" | "unit_sphere" | "unit_ball" => Some((floats(a)?, false)),
        "dirichlet" => Some((lens(&floats(a)?), false)),
        "choose_sorted" => {
            let (n, k) = a.split_once(',').ok_or("choose_sorted args")?;
            Some((
                vec![bits(n)?, k.parse::<f64>().map_err(|e| e.to_string())?],
                false,
            ))
        }
        "shuffle" => {
            let n = a.parse::<u64>().map_err(|e| e.to_string())?;
            let mut v = vec![f64::from(u32::try_from(n).map_err(|e| e.to_string())?)];
            v.extend((0..n).map(f64::from_bits));
            Some((v, false))
        }
        "alias_build" | "alias_weights_from_float" | "alias_build_float" => {
            let v = if name == "alias_build" {
                ints(a)?
            } else {
                floats(a)?
            };
            Some((v, false))
        }
        "uniform_open" => Some((vec![bits(variant.get(1..).unwrap_or(""))?], false)),
        "cholesky_lower" => {
            let (n, c) = a.split_once(';').ok_or("cholesky args")?;
            let mut v = lens(&floats(c)?);
            let n = n.parse::<f64>().map_err(|e| e.to_string())?;
            v.push(n);
            if variant.starts_with("badlower/") {
                v.push(n * n + 1.0);
            }
            Some((v, false))
        }
        "multivariate_normal" => {
            let (m, l) = a.split_once(';').ok_or("mvn args")?;
            let mean = floats(m)?;
            let mut v = lens(&mean);
            v.extend(lens(&floats(l)?));
            v.push(num(mean.len() + usize::from(variant.starts_with("badout/"))));
            Some((v, false))
        }
        _ => None,
    })
}

/// The last record of one row.
fn replay(
    name: &str,
    number: u32,
    variant: &str,
    a: &str,
    f32m: bool,
    expected_error: &str,
) -> Result<Rec, String> {
    let error = expected_error != "-";
    // A row with no seed in its case needs no words.
    let mut ch = Chain::new(f32m, seg(variant, 's').unwrap_or(0));
    ch.error = error;
    if variant.starts_with("zero/") && name == "unit_sphere" {
        ch.words.fill(0.0);
    }
    let index = usize::try_from(seg(variant, 'i').unwrap_or(0)).map_err(|e| e.to_string())?;
    if let Some((prefix, sequential)) = simple(name, variant, a)? {
        if error {
            if matches!(number, 14 | 23 | 27 | 28 | 37) {
                return Ok(rec(f32m, number, prefix).0);
            }
            ch.error = false;
            for _ in 0..if sequential && !expected_error.starts_with("InvalidInput:") {
                index
            } else {
                0
            } {
                ch.next(number, &prefix)?;
            }
            return Ok(ch.fixed(number, &prefix));
        }
        return seq(
            &mut ch,
            number,
            &prefix,
            if sequential { index + 1 } else { 1 },
        );
    }
    stateful(name, number, variant, a, error, &mut ch, index)
}

fn seq(ch: &mut Chain, number: u32, prefix: &[f64], n: usize) -> Result<Rec, String> {
    let mut r = None;
    for _ in 0..n {
        r = Some(ch.next(number, prefix)?);
    }
    r.ok_or_else(|| "no call".to_string())
}

/// The functions that carry state from call to call.
fn stateful(
    name: &str,
    number: u32,
    variant: &str,
    a: &str,
    error: bool,
    ch: &mut Chain,
    index: usize,
) -> Result<Rec, String> {
    let f32m = ch.f32m;
    let mut last = None;
    match name {
        "alias_sample" => {
            let w = ints(a)?;
            let (b, _) = rec(f32m, 23, w.clone());
            let n = w.len();
            let part = |from: usize| b.out.iter().skip(from).take(n).copied().collect::<Vec<_>>();
            let mut p = lens(&part(1));
            p.extend(lens(&part(1 + n)));
            p.push(b.out.first().copied().unwrap_or(0.0));
            if error {
                return Ok(ch.fixed(number, &p));
            }
            seq(ch, number, &p, index + 1)
        }
        "multinomial" => Err("multinomial: use the row form".to_string()),
        "reservoir_offer" => {
            let (n, k) = a.split_once(',').ok_or("reservoir_offer args")?;
            let (n, k) = (
                n.parse::<u64>().map_err(|e| e.to_string())?,
                k.parse::<usize>().map_err(|e| e.to_string())?,
            );
            let (mut items, mut offered) = (vec![0.0; k], 0.0);
            for item in 0..n {
                let mut p = lens(&items);
                p.extend([offered, f64::from_bits(item)]);
                let r = ch.next(number, &p)?;
                if r.status != 0 {
                    return Ok(r);
                }
                items = r.out.iter().take(k).copied().collect();
                offered = r.out.get(k).copied().unwrap_or(0.0);
                last = Some(r);
            }
            last.ok_or_else(|| "reservoir_offer: no call".to_string())
        }
        "weighted_reservoir_offer" => {
            let k = usize::try_from(seg(variant, 'k').ok_or("no k")?).map_err(|e| e.to_string())?;
            let (mut items, mut keys, mut len) = (vec![0.0; k], vec![0.0; k], 0.0);
            for (i, w) in floats(a)?.into_iter().enumerate() {
                let mut p = lens(&items);
                p.extend(lens(&keys));
                p.extend([len, f64::from_bits(i as u64), w]);
                let r = ch.next(number, &p)?;
                if r.status != 0 {
                    return Ok(r);
                }
                items = r.out.iter().take(k).copied().collect();
                keys = r.out.iter().skip(k).take(k).copied().collect();
                len = r.out.get(2 * k).copied().unwrap_or(0.0);
                last = Some(r);
            }
            last.ok_or_else(|| "weighted_reservoir_offer: no call".to_string())
        }
        "reservoir_skip_next" => {
            let v = a.split(',').collect::<Vec<_>>();
            let k = bits(at(&v, 0)?)?;
            if error {
                let w = at(&v, 1)?.parse::<f64>().unwrap_or(f64::NAN);
                return Ok(ch.fixed(number, &[k, w]));
            }
            let mut w = ch.next(43, &[k])?.out.first().copied().unwrap_or(0.0);
            for _ in 0..index {
                let r = ch.next(number, &[k, w])?;
                w = r.out.first().copied().unwrap_or(0.0);
                last = Some(r);
            }
            last.ok_or_else(|| "reservoir_skip_next: no call".to_string())
        }
        _ => Err(format!("{name}: no rule")),
    }
}

fn expected(error: &str, r: &Rec) -> bool {
    match error {
        "-" => r.status == 0,
        "NoValue" => r.status & 0xff == 2,
        "NoConvergence" => r.status & 0xff == 3,
        e => r.status & 0xff == 1 && r.field == e.strip_prefix("InvalidInput:").unwrap_or(e),
    }
}

fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".to_string();
    }
    v.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn main() -> ExitCode {
    let (mut text, mut count, mut failures) = (String::new(), 0_usize, Vec::new());
    let mut seen = [false; 46];
    for (file, f32file) in FILES {
        let mut lines = file.lines().filter(|l| !l.starts_with('#'));
        lines.next();
        for line in lines {
            let f: Vec<&str> = line.split('\t').collect();
            let (name, variant) = (
                f.first().copied().unwrap_or(""),
                f.get(1).copied().unwrap_or(""),
            );
            let Some(number) = FUNCTION_NAMES
                .iter()
                .position(|n| n.to_bytes() == name.as_bytes())
            else {
                continue;
            };
            let number = u32::try_from(number).unwrap_or(u32::MAX);
            let multinomial = name == "multinomial";
            let error = f
                .get(if multinomial { 5 } else { 3 })
                .copied()
                .unwrap_or("-");
            let args = f.get(2).copied().unwrap_or("");
            let f32m = f32file || variant.starts_with("f32");
            let result = if multinomial {
                multi(f32m, variant, &f)
            } else {
                replay(name, number, variant, args, f32m, error)
            };
            match result {
                Ok(r) if expected(error, &r) => {
                    if let Some(s) = seen.get_mut(usize::try_from(number).unwrap_or(usize::MAX)) {
                        *s = true;
                    }
                    count += 1;
                    let ty = if f32m { "f32" } else { "f64" };
                    let field = if r.field.is_empty() { "-" } else { &r.field };
                    let _ = writeln!(
                        text,
                        "R {ty} {name} {variant} {} {} {} {field}",
                        hex(&r.args),
                        hex(&r.out),
                        r.status
                    );
                }
                Ok(r) => failures.push(format!(
                    "{name} {variant} {args}: wanted {error}, got status {} field {:?}",
                    r.status, r.field
                )),
                Err(e) => failures.push(format!("{name} {variant} {args}: {e}")),
            }
        }
    }
    von_mises_rows(&mut text, &mut count, &mut seen, &mut failures);
    for (n, s) in seen.iter().enumerate() {
        if !s {
            failures.push(format!("function {n} has no row"));
        }
    }
    if failures.is_empty() {
        let _ = writeln!(text, "END {count}");
        let _ = std::io::stdout().write_all(text.as_bytes());
        ExitCode::SUCCESS
    } else {
        let mut report = format!(
            "{} failures, first {}:\n",
            failures.len(),
            failures.len().min(20)
        );
        for x in failures.iter().take(20) {
            let _ = writeln!(report, "{x}");
        }
        let _ = std::io::stderr().write_all(report.as_bytes());
        ExitCode::FAILURE
    }
}

/// Row of `multinomial.tsv`: function, case, n, weights, length, error, ...
fn multi(f32m: bool, variant: &str, f: &[&str]) -> Result<Rec, String> {
    let seed = seg(variant, 's').ok_or("no seed")?;
    let ch = Chain::new(f32m, seed);
    let mut p = vec![bits(at(f, 2)?)?];
    p.extend(lens(&floats(at(f, 3)?)?));
    p.push(at(f, 4)?.parse::<f64>().map_err(|e| e.to_string())?);
    if at(f, 5)? != "-" {
        return Ok(ch.fixed(32, &p));
    }
    let mut c = ch;
    c.next(32, &p)
}

/// `von_mises` has no sample rows in the fixtures (its reference is the mean of cos). Replay one
/// seeded call per type, so the native and the wasm build are compared on the same words.
fn von_mises_rows(
    text: &mut String,
    count: &mut usize,
    seen: &mut [bool],
    failures: &mut Vec<String>,
) {
    // The other language bindings of `von_mises` are later rows: `--skip-von-mises` leaves it out.
    if std::env::args().any(|a| a == "--skip-von-mises") {
        if let Some(s) = seen.get_mut(45) {
            *s = true;
        }
        return;
    }
    for f32m in [false, true] {
        let mut ch = Chain::new(f32m, 7);
        match ch.next(45, &[0.5, 2.0]) {
            Ok(r) if r.status == 0 => {
                if let Some(s) = seen.get_mut(45) {
                    *s = true;
                }
                *count += 1;
                let ty = if f32m { "f32" } else { "f64" };
                let _ = writeln!(
                    text,
                    "R {ty} von_mises s7 {} {} {} -",
                    hex(&r.args),
                    hex(&r.out),
                    r.status
                );
            }
            Ok(r) => failures.push(format!("von_mises: status {}", r.status)),
            Err(e) => failures.push(format!("von_mises: {e}")),
        }
    }
}
