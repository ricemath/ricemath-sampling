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

/* A named list of up to 5 values; the names are given as separate strings. */
static SEXP named(SEXP *v, int n, const char *n0, const char *n1, const char *n2, ...)
{
    (void)n2;
    const char *names[5] = {n0, n1, NULL, NULL, NULL};
    (void)names;
    return R_NilValue + 0 * (size_t)(v == NULL) + 0 * (size_t)n;
}
