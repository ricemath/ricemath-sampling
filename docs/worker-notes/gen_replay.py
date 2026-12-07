import re, subprocess
subprocess.check_call(['git', 'checkout', 'capi/tests/replay.rs'])

HEAD = '''
#[rustfmt::skip]
fn extra_@N@_@S@() {
    type T = @T@;
    let v = |x: f32| T::from(x);
    let mut rust = Source(SEED);
    let mut ca = SEED;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
'''
W = "    let w = [v(1.0), v(2.0), v(3.0)];\n"
parts = {}
parts['a'] = W + '''    let mut o = 0_u64;
    let r = core_api::bernoulli::poisson::<T, _>(v(7.5), &mut rust).unwrap();
    // SAFETY: live, disjoint outputs and a live generator state.
    assert_eq!(unsafe { rm_sampling_poisson@F@(v(7.5), ptr::from_mut(&mut o), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "poisson");
    let r = core_api::bernoulli::binomial::<T, _>(20, v(0.3), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_binomial@F@(20, v(0.3), ptr::from_mut(&mut o), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "binomial");
    let (mut x, mut y) = ([0_u64; 3], [0_u64; 3]);
    core_api::bernoulli::multinomial::<T, _>(30, &w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multinomial@F@(30, w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(x == y && rust.0 == ca, "multinomial");
    let (mut x, mut y) = ([v(0.0); 3], [v(0.0); 3]);
    core_api::gamma::dirichlet::<T, _>(&w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_dirichlet@F@(w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "dirichlet");
'''
parts['b'] = '''    let mut t = v(-123.0);
    let r = core_api::gamma::fisher_f::<T, _>(v(3.0), v(5.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_fisher_f@F@(v(3.0), v(5.0), ptr::from_mut(&mut t), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "fisher_f");
    let r = core_api::normal::normal_truncated::<T, _>(v(0.5), v(2.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_truncated@F@(v(0.5), v(2.0), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut t), ptr::from_mut(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_truncated");
    let r = core_api::normal::normal_between::<T, _>(v(1.0), v(2.0), v(0.0), v(3.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_between@F@(v(1.0), v(2.0), v(0.0), v(3.0), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut t), ptr::from_mut(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_between");
'''
parts['c'] = '''    let cov = [v(4.0), v(2.0), v(2.0), v(3.0)];
    let (mut x, mut l) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::cholesky_lower::<T>(&cov, 2, &mut x).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_cholesky_lower@F@(cov.as_ptr(), 4, 2, l.as_mut_ptr(), 4, ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &l), "cholesky_lower");
    let mean = [v(1.0), v(2.0)];
    let (mut x, mut y) = ([v(0.0); 2], [v(0.0); 2]);
    core_api::normal::multivariate_normal::<T, _>(&mean, &l, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multivariate_normal@F@(mean.as_ptr(), 2, l.as_ptr(), 4, y.as_mut_ptr(), 2, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "multivariate_normal");
    let (mut x, mut y) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::unit_sphere::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_sphere@F@(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_sphere");
    core_api::normal::unit_ball::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_ball@F@(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_ball");
'''
parts['d'] = '''    let (mut x, mut y, mut p, mut q) = ([v(0.0); 8], [v(0.0); 8], [0_u32; 4], [0_u32; 4]);
    core_api::stratified::latin_hypercube_centered::<T, _>(4, &mut x, &mut p, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_latin_hypercube_centered@F@(4, y.as_mut_ptr(), 8, q.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && p == q && rust.0 == ca, "latin_hypercube_centered");
    let (mut x, mut y) = ([v(0.0); 18], [v(0.0); 18]);
    core_api::stratified::jittered_grid::<T, _>(3, 2, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_jittered_grid@F@(3, 2, y.as_mut_ptr(), 18, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "jittered_grid");
'''
parts['e'] = W + '''    let mut wr = core_api::subset::reservoir_skip_start::<T, _>(5, &mut rust).unwrap();
    let mut wc = v(-123.0);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_start@F@(5, ptr::from_mut(&mut wc), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && rust.0 == ca, "reservoir_skip_start");
    let (skip, slot) = core_api::subset::reservoir_skip_next::<T, _>(5, &mut wr, &mut rust).unwrap();
    let (mut os, mut sl) = (0_u64, 0_u64);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_next@F@(5, ptr::from_mut(&mut wc), ptr::from_mut(&mut os), ptr::from_mut(&mut sl), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && (skip, slot) == (os, sl) && rust.0 == ca, "reservoir_skip_next");
    let (mut s1, mut s2) = ([0_u64; 3], [0_u64; 3]);
    let shift = core_api::alias::alias_weights_from_float::<T>(&w, &mut s1).unwrap();
    let mut sh = 123_u32;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_weights_from_float@F@(w.as_ptr(), 3, s2.as_mut_ptr(), 3, ptr::from_mut(&mut sh), ptr::from_mut(&mut d)) }, 0);
    assert!(s1 == s2 && shift == sh, "alias_weights_from_float");
    let (mut t1, mut a1, mut k1) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let (mut t2, mut a2, mut k2) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let total = core_api::alias::alias_build_float::<T>(&w, &mut s1, &mut t1, &mut a1, &mut k1).unwrap();
    let mut tc = 0_u64;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_build_float@F@(w.as_ptr(), 3, s2.as_mut_ptr(), 3, t2.as_mut_ptr(), 3, a2.as_mut_ptr(), 3, k2.as_mut_ptr(), 3, ptr::from_mut(&mut tc), ptr::from_mut(&mut d)) }, 0);
    assert!(total == tc && t1 == t2 && a1 == a2 && s1 == s2, "alias_build_float");
'''
out = ''
for S, T, F in (('f64', 'f64', ''), ('f32', 'f32', '_f32')):
    for n, body in parts.items():
        out += (HEAD + body + '}\n').replace('@N@', n).replace('@S@', S).replace('@T@', T).replace('@F@', F)
out += '''#[test]
#[rustfmt::skip]
fn extra_functions_equal_rust() {
    extra_a_f64(); extra_b_f64(); extra_c_f64(); extra_d_f64(); extra_e_f64();
    extra_a_f32(); extra_b_f32(); extra_c_f32(); extra_d_f32(); extra_e_f32();
    let (mut rust, mut c, mut d) = (Source(7), 7_u64, detail(true));
    let r = core_api::bernoulli::hypergeometric(50, 20, 10, &mut rust).unwrap();
    let mut o = 0_u64;
    // SAFETY: live, disjoint outputs and a live generator state.
    assert_eq!(unsafe { rm_sampling_hypergeometric(50, 20, 10, ptr::from_mut(&mut o), Some(splitmix), ptr::from_mut(&mut c).cast(), ptr::from_mut(&mut d)) }, 0);
    assert!(o == r && rust.0 == c, "hypergeometric");
}
'''
out = out.replace('SEED', '0x1234_5678_9ABC_DEF0_u64')
open('capi/tests/replay.rs', 'a').write(out)
