/* R interface of ricemath-sampling: one .Call entry over the C library of capi/. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <errno.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_sampling.h"

typedef rm_sampling_error_detail rm_det;

/* A random source: a list of given words (kind 0) or a SplitMix64 stream (kind 1). */
typedef struct {
    int kind;
    uint64_t *words;
    size_t n, pos;
    uint64_t state;
    int exhausted;
} rm_rng;

static uint64_t next_word(void *ctx)
{
    rm_rng *g = (rm_rng *)ctx;
    if (g->kind == 0) {
        if (g->pos < g->n)
            return g->words[g->pos++];
        g->exhausted = 1;
        return 0;
    }
    g->state += 0x9E3779B97F4A7C15ULL;
    uint64_t z = g->state;
    z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
    z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
    return z ^ (z >> 31);
}

/* ---- argument readers: a malformed R argument is an R error, never a stop of the process ---- */

static SEXP arg(SEXP a, int i)
{
    if (!Rf_isNewList(a) || i >= Rf_length(a))
        Rf_error("argument %d is missing", i + 1);
    return VECTOR_ELT(a, i);
}

static double num(SEXP a, int i)
{
    SEXP v = arg(a, i);
    if (!(Rf_isReal(v) || Rf_isInteger(v) || Rf_isLogical(v)) || XLENGTH(v) != 1)
        Rf_error("argument %d must be one number", i + 1);
    return Rf_asReal(v);
}

static size_t count(SEXP a, int i)
{
    double x = num(a, i);
    if (!(x >= 0.0 && x <= 9007199254740992.0) || x != floor(x))
        Rf_error("argument %d must be a whole number from 0 to 2^53", i + 1);
    return (size_t)x;
}

static uint64_t one_u64(SEXP v, size_t k, int i)
{
    if (Rf_isString(v)) {
        const char *s = CHAR(STRING_ELT(v, (R_xlen_t)k));
        if (s[0] == '0' && (s[1] == 'x' || s[1] == 'X'))
            s += 2;
        size_t len = strlen(s);
        if (len == 0 || len > 16 || strspn(s, "0123456789abcdefABCDEF") != len)
            Rf_error("argument %d: 64-bit text must have 1 to 16 hex digits", i + 1);
        return (uint64_t)strtoull(s, NULL, 16);
    }
    if (Rf_isReal(v) || Rf_isInteger(v)) {
        double x = Rf_isReal(v) ? REAL(v)[k] : (INTEGER(v)[k] == NA_INTEGER ? -1.0 : INTEGER(v)[k]);
        if (!(x >= 0.0 && x <= 9007199254740992.0) || x != floor(x))
            Rf_error("argument %d: use a whole number from 0 to 2^53, or hex text", i + 1);
        return (uint64_t)x;
    }
    Rf_error("argument %d must be numbers or hex text", i + 1);
    return 0;
}

static uint64_t *u64s(SEXP a, int i, size_t *len)
{
    SEXP v = arg(a, i);
    size_t n = (size_t)XLENGTH(v);
    uint64_t *p = (uint64_t *)R_alloc(n + 1, sizeof(uint64_t));
    for (size_t k = 0; k < n; k++)
        p[k] = one_u64(v, k, i);
    *len = n;
    return p;
}

static uint32_t *u32s(SEXP a, int i, size_t *len)
{
    SEXP v = arg(a, i);
    if (!(Rf_isReal(v) || Rf_isInteger(v)))
        Rf_error("argument %d must be numbers", i + 1);
    size_t n = (size_t)XLENGTH(v);
    uint32_t *p = (uint32_t *)R_alloc(n + 1, sizeof(uint32_t));
    for (size_t k = 0; k < n; k++) {
        double x = Rf_isReal(v) ? REAL(v)[k] : (INTEGER(v)[k] == NA_INTEGER ? -1.0 : INTEGER(v)[k]);
        if (!(x >= 0.0 && x <= 4294967295.0) || x != floor(x))
            Rf_error("argument %d must be whole numbers from 0 to 2^32-1", i + 1);
        p[k] = (uint32_t)x;
    }
    *len = n;
    return p;
}

static void to_t(void *dst, const double *src, size_t n)
{
    memcpy(dst, src, n * sizeof(double));
}

static void to_t_f32(void *dst, const double *src, size_t n)
{
    float *p = (float *)dst;
    for (size_t k = 0; k < n; k++)
        p[k] = (float)src[k];
}

static void *tarr(SEXP a, int i, size_t *len, size_t width, void (*conv)(void *, const double *, size_t))
{
    SEXP v = arg(a, i);
    if (!(Rf_isReal(v) || Rf_isInteger(v)))
        Rf_error("argument %d must be numbers", i + 1);
    SEXP d = PROTECT(Rf_coerceVector(v, REALSXP));
    size_t n = (size_t)XLENGTH(d);
    void *p = R_alloc(n + 1, width);
    conv(p, REAL(d), n);
    UNPROTECT(1);
    *len = n;
    return p;
}

/* ---- result builders ---- */

static SEXP mk_hex(const uint64_t *p, size_t n)
{
    SEXP r = PROTECT(Rf_allocVector(STRSXP, (R_xlen_t)n));
    char buf[24];
    for (size_t k = 0; k < n; k++) {
        snprintf(buf, sizeof buf, "%016llx", (unsigned long long)p[k]);
        SET_STRING_ELT(r, (R_xlen_t)k, Rf_mkChar(buf));
    }
    UNPROTECT(1);
    return r;
}

static SEXP mk_u32(const uint32_t *p, size_t n)
{
    SEXP r = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    for (size_t k = 0; k < n; k++)
        REAL(r)[k] = (double)p[k];
    UNPROTECT(1);
    return r;
}

static SEXP mk_t(const double *p, size_t n)
{
    SEXP r = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    memcpy(REAL(r), p, n * sizeof(double));
    UNPROTECT(1);
    return r;
}

static SEXP mk_t_f32(const float *p, size_t n)
{
    SEXP r = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    for (size_t k = 0; k < n; k++)
        REAL(r)[k] = (double)p[k];
    UNPROTECT(1);
    return r;
}

/* A named list of n values; the n names follow as strings. */
static SEXP named(SEXP *v, int n, ...)
{
    va_list ap;
    SEXP r = PROTECT(Rf_allocVector(VECSXP, n));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, n));
    va_start(ap, n);
    for (int k = 0; k < n; k++) {
        SET_VECTOR_ELT(r, k, v[k]);
        SET_STRING_ELT(nm, k, Rf_mkChar(va_arg(ap, const char *)));
    }
    va_end(ap);
    Rf_setAttrib(r, R_NamesSymbol, nm);
    UNPROTECT(2);
    return r;
}

/* The answer of every call: list(status, field, reason, value). */
static SEXP fin(int32_t code, const rm_det *d, SEXP value)
{
    PROTECT(value);
    SEXP v[4];
    v[0] = PROTECT(Rf_ScalarInteger(code));
    v[1] = PROTECT(Rf_mkString(code ? d->field : ""));
    v[2] = PROTECT(Rf_mkString(code ? d->reason : ""));
    v[3] = value;
    SEXP r = named(v, 4, "status", "field", "reason", "value");
    UNPROTECT(4);
    return r;
}

typedef SEXP (*rm_fn)(SEXP, rm_rng *);

static SEXP f_uniform_below(SEXP a, rm_rng *g)
{
    size_t k = 0;
    uint64_t o = 0;
    rm_det d = {0};
    uint64_t n = *u64s(a, 0, &k);
    int32_t c = rm_sampling_uniform_below(n, next_word, g, &o, &d);
    return fin(c, &d, c ? R_NilValue : mk_hex(&o, 1));
}

static SEXP f_bernoulli_ratio(SEXP a, rm_rng *g)
{
    size_t k = 0;
    int32_t o = 0;
    rm_det d = {0};
    uint64_t numer = *u64s(a, 0, &k);
    uint64_t den = *u64s(a, 1, &k);
    int32_t c = rm_sampling_bernoulli_ratio(numer, den, next_word, g, &o, &d);
    return fin(c, &d, c ? R_NilValue : Rf_ScalarInteger(o));
}

static SEXP f_hypergeometric(SEXP a, rm_rng *g)
{
    size_t k = 0;
    uint64_t o = 0;
    rm_det d = {0};
    uint64_t p = *u64s(a, 0, &k);
    uint64_t s = *u64s(a, 1, &k);
    uint64_t n = *u64s(a, 2, &k);
    int32_t c = rm_sampling_hypergeometric(p, s, n, &o, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : mk_hex(&o, 1));
}

static SEXP f_shuffle(SEXP a, rm_rng *g)
{
    size_t n = 0;
    rm_det d = {0};
    uint64_t *items = u64s(a, 0, &n);
    int32_t c = rm_sampling_shuffle_u64(items, n, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : mk_hex(items, n));
}

static SEXP f_choose_sorted(SEXP a, rm_rng *g)
{
    size_t k = 0;
    rm_det d = {0};
    uint64_t n = *u64s(a, 0, &k);
    size_t m = count(a, 1);
    uint64_t *out = (uint64_t *)R_alloc(m + 1, sizeof(uint64_t));
    memset(out, 0, (m + 1) * sizeof(uint64_t));
    int32_t c = rm_sampling_choose_sorted(n, out, m, next_word, g, &d);
    return fin(c, &d, c ? R_NilValue : mk_hex(out, m));
}

static SEXP f_reservoir_offer(SEXP a, rm_rng *g)
{
    size_t n = 0, k = 0;
    rm_det d = {0};
    uint64_t *items = u64s(a, 0, &n);
    uint64_t seen = *u64s(a, 1, &k);
    uint64_t item = *u64s(a, 2, &k);
    int32_t c = rm_sampling_reservoir_offer(items, n, &seen, item, next_word, g, &d);
    if (c)
        return fin(c, &d, R_NilValue);
    SEXP v[2];
    v[0] = PROTECT(mk_hex(items, n));
    v[1] = PROTECT(mk_hex(&seen, 1));
    SEXP r = fin(0, &d, named(v, 2, "items", "seen"));
    UNPROTECT(2);
    return r;
}

static SEXP f_alias_build(SEXP a, rm_rng *g)
{
    size_t n = 0;
    rm_det d = {0};
    uint64_t total = 0;
    (void)g;
    uint64_t *w = u64s(a, 0, &n);
    uint64_t *thr = (uint64_t *)R_alloc(n + 1, sizeof(uint64_t));
    uint32_t *al = (uint32_t *)R_alloc(n + 1, sizeof(uint32_t));
    uint32_t *wk = (uint32_t *)R_alloc(n + 1, sizeof(uint32_t));
    memset(thr, 0, (n + 1) * sizeof(uint64_t));
    memset(al, 0, (n + 1) * sizeof(uint32_t));
    memset(wk, 0, (n + 1) * sizeof(uint32_t));
    int32_t c = rm_sampling_alias_build(w, n, thr, n, al, n, wk, n, &total, &d);
    if (c)
        return fin(c, &d, R_NilValue);
    SEXP v[4];
    v[0] = PROTECT(mk_hex(&total, 1));
    v[1] = PROTECT(mk_hex(thr, n));
    v[2] = PROTECT(mk_u32(al, n));
    v[3] = PROTECT(mk_u32(wk, n));
    SEXP r = fin(0, &d, named(v, 4, "result", "threshold", "alias", "work"));
    UNPROTECT(4);
    return r;
}

static SEXP f_alias_sample(SEXP a, rm_rng *g)
{
    size_t tl = 0, al = 0, k = 0, o = 0;
    rm_det d = {0};
    uint64_t *thr = u64s(a, 0, &tl);
    uint32_t *alias = u32s(a, 1, &al);
    uint64_t total = *u64s(a, 2, &k);
    int32_t c = rm_sampling_alias_sample(thr, tl, alias, al, total, next_word, g, &o, &d);
    return fin(c, &d, c ? R_NilValue : Rf_ScalarReal((double)o));
}

#define T double
#define SFX
#include "ricemath_t.h"
#undef T
#undef SFX
#define T float
#define SFX _f32
#include "ricemath_t.h"
#undef T
#undef SFX

#define E(n) {#n, f_##n}
#define E32(n) {#n "_f32", f_##n##_f32}
#define BOTH(n) E(n), E32(n)

static const struct {
    const char *name;
    rm_fn fn;
} TABLE[] = {
    BOTH(standard_normal), BOTH(uniform_fine), BOTH(normal_tail), BOTH(exponential),
    BOTH(chi_squared), BOTH(student_t), BOTH(normal), BOTH(weibull), BOTH(gumbel),
    BOTH(logistic), BOTH(cauchy), BOTH(pareto), BOTH(von_mises), BOTH(gamma), BOTH(beta),
    BOTH(normal_truncated), BOTH(normal_between), BOTH(fisher_f), BOTH(uniform_open),
    BOTH(bernoulli), BOTH(geometric), BOTH(poisson), BOTH(binomial), BOTH(multinomial),
    BOTH(weighted_reservoir_offer), BOTH(alias_weights_from_float), BOTH(alias_build_float),
    BOTH(stratified), BOTH(latin_hypercube), BOTH(latin_hypercube_centered),
    BOTH(jittered_grid), BOTH(cholesky_lower), BOTH(multivariate_normal), BOTH(unit_sphere),
    BOTH(unit_ball), BOTH(dirichlet), BOTH(reservoir_skip_start), BOTH(reservoir_skip_next),
    E(uniform_below), E(bernoulli_ratio), E(hypergeometric), E(shuffle), E(choose_sorted),
    E(reservoir_offer), E(alias_build), E(alias_sample),
};

static void rng_free(SEXP p)
{
    rm_rng *g = (rm_rng *)R_ExternalPtrAddr(p);
    if (g) {
        free(g->words);
        free(g);
        R_ClearExternalPtr(p);
    }
}

/* kind 0: the words of x in order; kind 1: SplitMix64 with the seed x. */
SEXP rm_rng_new(SEXP kind, SEXP x)
{
    int k = Rf_asInteger(kind);
    SEXP list = PROTECT(Rf_allocVector(VECSXP, 1));
    SET_VECTOR_ELT(list, 0, x);
    size_t n = 0;
    uint64_t *w = u64s(list, 0, &n);
    if (k != 0 && n != 1)
        Rf_error("the seed must be one number");
    rm_rng *g = (rm_rng *)calloc(1, sizeof(rm_rng));
    if (g == NULL)
        Rf_error("out of memory");
    g->kind = k == 0 ? 0 : 1;
    if (g->kind == 0) {
        g->words = (uint64_t *)malloc((n + 1) * sizeof(uint64_t));
        if (g->words == NULL) {
            free(g);
            Rf_error("out of memory");
        }
        memcpy(g->words, w, n * sizeof(uint64_t));
        g->n = n;
    } else {
        g->state = w[0];
    }
    SEXP p = PROTECT(R_MakeExternalPtr(g, Rf_install("ricemath_rng"), R_NilValue));
    R_RegisterCFinalizerEx(p, rng_free, TRUE);
    UNPROTECT(2);
    return p;
}

/* Words left in a replay source; NA for a SplitMix64 source. */
SEXP rm_rng_left(SEXP p)
{
    rm_rng *g = TYPEOF(p) == EXTPTRSXP ? (rm_rng *)R_ExternalPtrAddr(p) : NULL;
    if (g == NULL)
        Rf_error("the random source is not valid");
    return Rf_ScalarReal(g->kind == 0 ? (double)(g->n - g->pos) : NA_REAL);
}

SEXP rm_call(SEXP name, SEXP args, SEXP rng)
{
    if (!Rf_isString(name) || XLENGTH(name) != 1)
        Rf_error("the function name must be one string");
    rm_rng *g = TYPEOF(rng) == EXTPTRSXP ? (rm_rng *)R_ExternalPtrAddr(rng) : NULL;
    rm_rng none = {0};
    if (g == NULL)
        g = &none; /* functions without a random source never call it; the others get zero words */
    const char *nm = CHAR(STRING_ELT(name, 0));
    for (size_t k = 0; k < sizeof TABLE / sizeof TABLE[0]; k++) {
        if (strcmp(TABLE[k].name, nm) != 0)
            continue;
        g->exhausted = 0;
        SEXP r = PROTECT(TABLE[k].fn(args, g));
        if (g->exhausted && INTEGER(VECTOR_ELT(r, 0))[0] == 0)
            Rf_error("the random source ran out of words");
        UNPROTECT(1);
        return r;
    }
    Rf_error("unknown function %s", nm);
    return R_NilValue;
}

SEXP rm_version(void)
{
    return Rf_mkString(rm_sampling_version());
}

SEXP rm_error_kind(SEXP code)
{
    int32_t c = (int32_t)Rf_asInteger(code);
    SEXP v[2];
    v[0] = PROTECT(Rf_ScalarInteger(rm_sampling_error_kind(c)));
    v[1] = PROTECT(Rf_mkString(rm_sampling_error_kind_name(c)));
    SEXP r = named(v, 2, "kind", "name");
    UNPROTECT(2);
    return r;
}

static const R_CallMethodDef CALLS[] = {
    {"rm_rng_new", (DL_FUNC)&rm_rng_new, 2},
    {"rm_rng_left", (DL_FUNC)&rm_rng_left, 1},
    {"rm_call", (DL_FUNC)&rm_call, 3},
    {"rm_version", (DL_FUNC)&rm_version, 0},
    {"rm_error_kind", (DL_FUNC)&rm_error_kind, 1},
    {NULL, NULL, 0},
};

void R_init_ricemathsampling(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
