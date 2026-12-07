import re
p = 'capi/tests/checks.rs'
s = open(p).read()
lines = s.split('\n')
pat = r'    null_case!\(rows, calls, source, rm_sampling_(normal_truncated|normal_between|fisher_f|dirichlet|poisson|binomial|multinomial|jittered_grid|reservoir_skip|unit_sphere|unit_ball|cholesky_lower|multivariate_normal|alias_weights_from_float|alias_build_float|latin_hypercube_centred|hypergeometric)'
new = [l for l in lines if re.match(pat, l)]
for l in new:
    lines.remove(l)
s = '\n'.join(lines)
fn = ("#[rustfmt::skip]\n"
      "fn extra_null_rows() -> (Vec<&'static str>, usize) {\n"
      "    let (mut rows, mut calls) = (Vec::new(), 0);\n"
      "    let mut source = Source { state: 1, calls: 0 };\n"
      "    let ctx = ptr::from_mut(&mut source).cast();\n"
      "    let (mut f64s, mut f32s, mut items, mut seen, mut out64) = ([123.0_f64; 2], [123.0_f32; 2], [77_u64; 2], 0_u64, 123_u64);\n"
      "    let (mut threshold, mut alias, mut work) = ([1_u64; 2], [0_u32; 2], [0_u32; 2]);\n"
      + '\n'.join(new) +
      "\n    (rows, calls)\n}\n")
s = s.replace('#[test]\n#[rustfmt::skip]\nfn required_null_pointers() {', fn + '#[test]\n#[rustfmt::skip]\nfn required_null_pointers() {', 1)
s = s.replace('    let header = include_str!', '    let (extra_rows, extra_calls) = extra_null_rows();\n    rows.extend(extra_rows);\n    calls += extra_calls;\n    let header = include_str!', 1)
open(p, 'w').write(s)
