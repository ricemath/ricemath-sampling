/* Wrappers of one precision. The includer defines T (double or float) and SFX (empty or _f32). */
#define CAT_(a, b) a##b
#define CAT(a, b) CAT_(a, b)
#define W(n) CAT(f_##n, SFX)
#define C(n) CAT(rm_sampling_##n, SFX)

#define SC0(n)                                                                       \
    static SEXP W(n)(SEXP a, rm_rng *g)                                              \
    {                                                                                \
        T o = 0;                                                                     \
        rm_det d = {0};                                                              \
        (void)a;                                                                     \
        int32_t c = C(n)(next_word, g, &o, &d);                                      \
        return fin(c, &d, c ? R_NilValue : Rf_ScalarReal((double)o));                \
    }
#define SC1(n)                                                                       \
    static SEXP W(n)(SEXP a, rm_rng *g)                                              \
    {                                                                                \
        T o = 0;                                                                     \
        rm_det d = {0};                                                              \
        int32_t c = C(n)((T)num(a, 0), next_word, g, &o, &d);                        \
        return fin(c, &d, c ? R_NilValue : Rf_ScalarReal((double)o));                \
    }
#define SC2(n)                                                                       \
    static SEXP W(n)(SEXP a, rm_rng *g)                                              \
    {                                                                                \
        T o = 0;                                                                     \
        rm_det d = {0};                                                              \
        int32_t c = C(n)((T)num(a, 0), (T)num(a, 1), next_word, g, &o, &d);          \
        return fin(c, &d, c ? R_NilValue : Rf_ScalarReal((double)o));                \
    }

SC0(standard_normal)
SC0(uniform_fine)
SC1(normal_tail)
SC1(exponential)
SC1(chi_squared)
SC1(student_t)
SC2(normal)
SC2(weibull)
SC2(gumbel)
SC2(logistic)
SC2(cauchy)
SC2(pareto)
SC2(von_mises)
SC2(gamma)
SC2(beta)
SC2(normal_truncated)

static SEXP W(normal_between)(SEXP a, rm_rng *g)
{
    T o = 0;
    rm_det d = {0};
    int32_t c = C(normal_between)((T)num(a, 0), (T)num(a, 1), (T)num(a, 2), (T)num(a, 3), next_word, g, &o, &d);
    return fin(c, &d, c ? R_NilValue : Rf_ScalarReal((double)o));
}

static SEXP W(fisher_f)(SEXP a, rm_rng *g)
{
    T o = 0;
    rm_det d = {0};
    int32_t c = C(fisher_f)((T)num(a, 0), (T)num(a, 1), &o, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : Rf_ScalarReal((double)o));
}

static SEXP W(uniform_open)(SEXP a, rm_rng *g)
{
    T o = 0;
    rm_det d = {0};
    (void)g;
    size_t k = 0;
    int32_t c = C(uniform_open)(*u64s(a, 0, &k), &o, &d);
    return fin(c, &d, c ? R_NilValue : Rf_ScalarReal((double)o));
}

static SEXP W(bernoulli)(SEXP a, rm_rng *g)
{
    int32_t o = 0;
    rm_det d = {0};
    int32_t c = C(bernoulli)((T)num(a, 0), next_word, g, &o, &d);
    return fin(c, &d, c ? R_NilValue : Rf_ScalarInteger(o));
}

static SEXP W(geometric)(SEXP a, rm_rng *g)
{
    uint64_t o = 0;
    rm_det d = {0};
    int32_t c = C(geometric)((T)num(a, 0), next_word, g, &o, &d);
    return fin(c, &d, c ? R_NilValue : mk_hex(&o, 1));
}

static SEXP W(poisson)(SEXP a, rm_rng *g)
{
    uint64_t o = 0;
    rm_det d = {0};
    int32_t c = C(poisson)((T)num(a, 0), &o, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : mk_hex(&o, 1));
}

static SEXP W(binomial)(SEXP a, rm_rng *g)
{
    uint64_t o = 0;
    size_t k = 0;
    rm_det d = {0};
    uint64_t n = *u64s(a, 0, &k);
    int32_t c = C(binomial)(n, (T)num(a, 1), &o, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : mk_hex(&o, 1));
}

static SEXP W(multinomial)(SEXP a, rm_rng *g)
{
    size_t k = 0, wl = 0, ol = 0;
    rm_det d = {0};
    uint64_t n = *u64s(a, 0, &k);
    T *w = tarr(a, 1, &wl, sizeof(T), CAT(to_t, SFX));
    uint64_t *out = (uint64_t *)R_alloc(count(a, 2) + 1, sizeof(uint64_t));
    ol = count(a, 2);
    memset(out, 0, (ol + 1) * sizeof(uint64_t));
    int32_t c = C(multinomial)(n, w, wl, out, ol, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : mk_hex(out, ol));
}

static SEXP W(weighted_reservoir_offer)(SEXP a, rm_rng *g)
{
    size_t il = 0, kl = 0, ik = 0;
    rm_det d = {0};
    uint64_t *items = u64s(a, 0, &il);
    T *keys = tarr(a, 1, &kl, sizeof(T), CAT(to_t, SFX));
    size_t len = (size_t)num(a, 2);
    uint64_t item = *u64s(a, 3, &ik);
    int32_t c = C(weighted_reservoir_offer)(items, il, keys, kl, &len, item, (T)num(a, 4), next_word, g, &d);
    if (c)
        return fin(c, &d, R_NilValue);
    SEXP v[3];
    v[0] = Rf_protect(mk_hex(items, il));
    v[1] = Rf_protect(CAT(mk_t, SFX)(keys, kl));
    v[2] = Rf_protect(Rf_ScalarReal((double)len));
    SEXP r = fin(0, &d, named(v, 3, "items", "keys", "len"));
    Rf_unprotect(3);
    return r;
}

static SEXP W(alias_weights_from_float)(SEXP a, rm_rng *g)
{
    size_t wl = 0;
    rm_det d = {0};
    uint32_t o = 0;
    (void)g;
    T *w = tarr(a, 0, &wl, sizeof(T), CAT(to_t, SFX));
    uint64_t *scaled = (uint64_t *)R_alloc(wl + 1, sizeof(uint64_t));
    memset(scaled, 0, (wl + 1) * sizeof(uint64_t));
    int32_t c = C(alias_weights_from_float)(w, wl, scaled, wl, &o, &d);
    if (c)
        return fin(c, &d, R_NilValue);
    SEXP v[2];
    v[0] = Rf_protect(Rf_ScalarReal((double)o));
    v[1] = Rf_protect(mk_hex(scaled, wl));
    SEXP r = fin(0, &d, named(v, 2, "result", "scaled", NULL));
    Rf_unprotect(2);
    return r;
}

static SEXP W(alias_build_float)(SEXP a, rm_rng *g)
{
    size_t wl = 0;
    rm_det d = {0};
    uint64_t total = 0;
    (void)g;
    T *w = tarr(a, 0, &wl, sizeof(T), CAT(to_t, SFX));
    uint64_t *scaled = (uint64_t *)R_alloc(wl + 1, sizeof(uint64_t));
    uint64_t *thr = (uint64_t *)R_alloc(wl + 1, sizeof(uint64_t));
    uint32_t *al = (uint32_t *)R_alloc(wl + 1, sizeof(uint32_t));
    uint32_t *wk = (uint32_t *)R_alloc(wl + 1, sizeof(uint32_t));
    memset(scaled, 0, (wl + 1) * sizeof(uint64_t));
    memset(thr, 0, (wl + 1) * sizeof(uint64_t));
    memset(al, 0, (wl + 1) * sizeof(uint32_t));
    memset(wk, 0, (wl + 1) * sizeof(uint32_t));
    int32_t c = C(alias_build_float)(w, wl, scaled, wl, thr, wl, al, wl, wk, wl, &total, &d);
    if (c)
        return fin(c, &d, R_NilValue);
    SEXP v[5];
    v[0] = Rf_protect(mk_hex(&total, 1));
    v[1] = Rf_protect(mk_hex(scaled, wl));
    v[2] = Rf_protect(mk_hex(thr, wl));
    v[3] = Rf_protect(mk_u32(al, wl));
    v[4] = Rf_protect(mk_u32(wk, wl));
    SEXP r = fin(0, &d, named(v, 5, "result", "scaled", "threshold", "alias", "work"));
    Rf_unprotect(5);
    return r;
}

static SEXP W(stratified)(SEXP a, rm_rng *g)
{
    size_t n = count(a, 0);
    rm_det d = {0};
    T *out = (T *)R_alloc(n + 1, sizeof(T));
    memset(out, 0, (n + 1) * sizeof(T));
    int32_t c = C(stratified)(out, n, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : CAT(mk_t, SFX)(out, n));
}

#define LHS(n)                                                                       \
    static SEXP W(n)(SEXP a, rm_rng *g)                                              \
    {                                                                                \
        size_t m = count(a, 0), n_out = count(a, 1);                                 \
        rm_det d = {0};                                                              \
        T *out = (T *)R_alloc(n_out + 1, sizeof(T));                                 \
        uint32_t *perm = (uint32_t *)R_alloc(m + 1, sizeof(uint32_t));               \
        memset(out, 0, (n_out + 1) * sizeof(T));                                     \
        memset(perm, 0, (m + 1) * sizeof(uint32_t));                                 \
        int32_t c = C(n)(m, out, n_out, perm, m, next_word, g, &d);                  \
        return fin(c, &d, c ? R_NilValue : CAT(mk_t, SFX)(out, n_out));              \
    }
LHS(latin_hypercube)
LHS(latin_hypercube_centered)

static SEXP W(jittered_grid)(SEXP a, rm_rng *g)
{
    size_t k = count(a, 0), dim = count(a, 1), n_out = count(a, 2);
    rm_det d = {0};
    T *out = (T *)R_alloc(n_out + 1, sizeof(T));
    memset(out, 0, (n_out + 1) * sizeof(T));
    int32_t c = C(jittered_grid)((uint32_t)k, dim, out, n_out, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : CAT(mk_t, SFX)(out, n_out));
}

static SEXP W(cholesky_lower)(SEXP a, rm_rng *g)
{
    size_t cl = 0;
    rm_det d = {0};
    (void)g;
    T *cov = tarr(a, 0, &cl, sizeof(T), CAT(to_t, SFX));
    size_t n = count(a, 1), ll = count(a, 2);
    T *low = (T *)R_alloc(ll + 1, sizeof(T));
    memset(low, 0, (ll + 1) * sizeof(T));
    int32_t c = C(cholesky_lower)(cov, cl, n, low, ll, &d);
    return fin(c, &d, c ? R_NilValue : CAT(mk_t, SFX)(low, ll));
}

static SEXP W(multivariate_normal)(SEXP a, rm_rng *g)
{
    size_t ml = 0, ll = 0, n_out = count(a, 2);
    rm_det d = {0};
    T *mean = tarr(a, 0, &ml, sizeof(T), CAT(to_t, SFX));
    T *low = tarr(a, 1, &ll, sizeof(T), CAT(to_t, SFX));
    T *out = (T *)R_alloc(n_out + 1, sizeof(T));
    memset(out, 0, (n_out + 1) * sizeof(T));
    int32_t c = C(multivariate_normal)(mean, ml, low, ll, out, n_out, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : CAT(mk_t, SFX)(out, n_out));
}

#define OUTN(n)                                                                      \
    static SEXP W(n)(SEXP a, rm_rng *g)                                              \
    {                                                                                \
        size_t n_out = count(a, 0);                                                  \
        rm_det d = {0};                                                              \
        T *out = (T *)R_alloc(n_out + 1, sizeof(T));                                 \
        memset(out, 0, (n_out + 1) * sizeof(T));                                     \
        int32_t c = C(n)(out, n_out, next_word, g, &d);                              \
        return fin(c, &d, c ? R_NilValue : CAT(mk_t, SFX)(out, n_out));              \
    }
OUTN(unit_sphere)
OUTN(unit_ball)

static SEXP W(dirichlet)(SEXP a, rm_rng *g)
{
    size_t al = 0;
    rm_det d = {0};
    T *alpha = tarr(a, 0, &al, sizeof(T), CAT(to_t, SFX));
    T *out = (T *)R_alloc(al + 1, sizeof(T));
    memset(out, 0, (al + 1) * sizeof(T));
    int32_t c = C(dirichlet)(alpha, al, out, al, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : CAT(mk_t, SFX)(out, al));
}

static SEXP W(reservoir_skip_start)(SEXP a, rm_rng *g)
{
    size_t k = 0;
    T o = 0;
    rm_det d = {0};
    uint64_t kk = *u64s(a, 0, &k);
    int32_t c = C(reservoir_skip_start)(kk, &o, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : Rf_ScalarReal((double)o));
}

static SEXP W(reservoir_skip_next)(SEXP a, rm_rng *g)
{
    size_t k = 0;
    T w = (T)num(a, 1);
    uint64_t out = 0, slot = 0;
    rm_det d = {0};
    uint64_t kk = *u64s(a, 0, &k);
    int32_t c = C(reservoir_skip_next)(kk, &w, &out, &slot, next_word, g, &d);
    if (c)
        return fin(c, &d, R_NilValue);
    SEXP v[3];
    v[0] = Rf_protect(Rf_ScalarReal((double)w));
    v[1] = Rf_protect(mk_hex(&out, 1));
    v[2] = Rf_protect(mk_hex(&slot, 1));
    SEXP r = fin(0, &d, named(v, 3, "w", "result", "slot"));
    Rf_unprotect(3);
    return r;
}

#undef SC0
#undef SC1
#undef SC2
#undef LHS
#undef OUTN
#undef W
#undef C
#undef CAT
#undef CAT_
