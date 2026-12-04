/* Native Excel adapter: conversion and C API dispatch only. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_sampling.h"
#include <stddef.h>
#include <stdint.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>
static xll_callback callback;
static _Thread_local XLOPER12 result;
/* An Excel worksheet has at most 16384 columns; returned arrays are one row. */
static _Thread_local XLOPER12 output[16384];
static int excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback == NULL ? 1 : callback(fn, count, args, out);
}
static XLOPER12 *finish(int32_t code, double number) {
    int32_t kind = rm_sampling_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = number; }
    else { result.val.err = kind == RM_SAMPLING_INVALID_INPUT || kind == RM_SAMPLING_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
static int integer(double x, uint64_t *out) {
    if (!(x >= 0 && x <= 0x1p53) || floor(x) != x) { return 0; }
    *out = (uint64_t)x; return 1;
}
struct source { const uint64_t *words; size_t length; size_t position; int exhausted; };
static uint64_t next_word(void *context) {
    struct source *s = context;
    if (s->position >= s->length) { s->exhausted = 1; return 0; }
    return s->words[s->position++];
}
struct argument { double number; XLOPER12 *range; };
static int copy_cells(const XLOPER12 *cells, void *data, size_t n, char kind) {
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &cells[i]; uint64_t word = 0;
        if (cell->xltype != xltypeNum) { return RM_SAMPLING_INVALID_INPUT; }
        if (kind == 'F') { ((double *)data)[i] = cell->val.num; continue; }
        if (!integer(cell->val.num, &word) || (kind == 'J' && word > UINT32_MAX)) { return RM_SAMPLING_INVALID_INPUT; }
        if (kind == 'J') { ((uint32_t *)data)[i] = (uint32_t)word; } else { ((uint64_t *)data)[i] = word; }
    } return 0;
}
static int copy_range(const XLOPER12 *value, void **data, size_t *length, char kind) {
    if ((value->xltype & ~(uint32_t)(xlbitXLFree | xlbitDLLFree)) != xltypeMulti || value->val.array.rows < 0 || value->val.array.columns < 0) { return RM_SAMPLING_INVALID_INPUT; }
    size_t n = (size_t)value->val.array.rows * (size_t)value->val.array.columns;
    if (n > 16384 || (n != 0 && value->val.array.lparray == NULL)) { return RM_SAMPLING_INVALID_INPUT; }
    *data = calloc(n + 1, sizeof(uint64_t)); *length = n;
    if (*data == NULL) { return RM_SAMPLING_UNKNOWN_ERROR; } return copy_cells(value->val.array.lparray, *data, n, kind);
}
static int read_range(XLOPER12 *input, void **data, size_t *length, char kind) {
    XLOPER12 value = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &type};
    if (excel12v(xlCoerce, &value, 2, args) != xlretSuccess) { return RM_SAMPLING_UNKNOWN_ERROR; }
    int code = copy_range(&value, data, length, kind);
    XLOPER12 *owned[] = {&value}; (void)excel12v(xlFree, NULL, 1, owned); return code;
}
static double buffer_number(const void *p, size_t i, char kind) {
    if (kind == 'F') { return ((const double *)p)[i]; } if (kind == 'J') { return (double)((const uint32_t *)p)[i]; } return (double)((const uint64_t *)p)[i];
}
static void emit(double value, size_t *count) {
    if (*count < 16384) { output[*count].xltype = xltypeNum; output[(*count)++].val.num = value; }
}
static void emit_buffer(const void *p, size_t n, char kind, size_t *count) {
    for (size_t i = 0; i < n; ++i) { emit(buffer_number(p, i, kind), count); }
}
static int prepare(const char *kinds, const struct argument *args, void **p, size_t *n, double *d, uint64_t *u, struct source *source) {
    size_t capacity = 3;
    for (size_t i = 0; kinds[i] != '\0'; ++i) {
        d[i] = args[i].number; if (kinds[i] == 'D') { continue; }
        if (strchr("UZK", kinds[i]) != NULL) {
            if (!integer(d[i], &u[i]) || (kinds[i] == 'K' && u[i] > UINT32_MAX)) { return RM_SAMPLING_INVALID_INPUT; } continue;
        }
        int code = read_range(args[i].range, &p[i], &n[i], kinds[i]); if (code != 0) { return code; }
        if (kinds[i] == 'R') { source->words = p[i]; source->length = n[i]; } else { capacity += n[i]; }
    } return capacity > 16384 ? RM_SAMPLING_INVALID_INPUT : 0;
}
static void render(const char *layout, void *const *p, const size_t *n, const double *d, const uint64_t *u, double value, uint64_t slot, const char *kinds) {
    if (strcmp(layout, "v") == 0) { return; } size_t count = 0;
    for (size_t j = 0; layout[j] != '\0'; ++j) {
        char c = layout[j];
        if (c == 'v') { emit(value, &count); continue; } if (c == 't') { emit((double)slot, &count); continue; }
        if (c == 'w') { ++j; emit(d[(size_t)(layout[j] - '0')], &count); continue; }
        size_t i = (size_t)(c - '0'); if (p[i] != NULL) { emit_buffer(p[i], n[i], kinds[i], &count); } else { emit((double)u[i], &count); }
    }
    if (count == 0) { (void)finish(RM_SAMPLING_INVALID_INPUT, 0); return; }
    result.xltype = xltypeMulti; result.val.array.lparray = output; result.val.array.rows = 1; result.val.array.columns = (int32_t)count;
}
#define UDF(name, id, shape, args, help) FN_##name,
enum function {
#include "udf_list.h"
};
#undef UDF
static XLOPER12 *invoke(enum function fn, const char *kinds, const struct argument *args) {
    void *p[7] = {NULL}; size_t n[7] = {0}; double d[7] = {0}; uint64_t u[7] = {0}; struct source s = {0}; int32_t code = 0;
    double out = 0; uint64_t ui = 0; uint64_t slot = 0; uint32_t ki = 0; int32_t bi = 0; size_t zi = 0; const char *layout = "v"; double value = 0;
    size_t argc = strlen(kinds); code = prepare(kinds, args, p, n, d, u, &s);
    if (code == 0) { switch (fn) {
    case FN_uniform_open: code = rm_sampling_uniform_open(u[0],&out,NULL); layout = "v"; value = out; break;
    case FN_uniform_fine: code = rm_sampling_uniform_fine(next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_uniform_below: code = rm_sampling_uniform_below(u[0],next_word,&s,&ui,NULL); layout = "v"; value = (double)ui; break;
    case FN_alias_build: code = rm_sampling_alias_build(p[0],n[0],p[1],n[1],p[2],n[2],p[3],n[3],&ui,NULL); layout = "v123"; value = (double)ui; break;
    case FN_alias_sample: code = rm_sampling_alias_sample(p[0],n[0],p[1],n[1],u[2],next_word,&s,&zi,NULL); layout = "v"; value = (double)zi; break;
    case FN_alias_weights_from_float: code = rm_sampling_alias_weights_from_float(p[0],n[0],p[1],n[1],&ki,NULL); layout = "v1"; value = (double)ki; break;
    case FN_alias_build_float: code = rm_sampling_alias_build_float(p[0],n[0],p[1],n[1],p[2],n[2],p[3],n[3],p[4],n[4],&ui,NULL); layout = "v1234"; value = (double)ui; break;
    case FN_exponential: code = rm_sampling_exponential(d[0],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_weibull: code = rm_sampling_weibull(d[0],d[1],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_gumbel: code = rm_sampling_gumbel(d[0],d[1],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_logistic: code = rm_sampling_logistic(d[0],d[1],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_cauchy: code = rm_sampling_cauchy(d[0],d[1],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_pareto: code = rm_sampling_pareto(d[0],d[1],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_standard_normal: code = rm_sampling_standard_normal(next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_normal: code = rm_sampling_normal(d[0],d[1],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_normal_tail: code = rm_sampling_normal_tail(d[0],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_normal_truncated: code = rm_sampling_normal_truncated(d[0],d[1],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_normal_between: code = rm_sampling_normal_between(d[0],d[1],d[2],d[3],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_cholesky_lower: code = rm_sampling_cholesky_lower(p[0],n[0],u[1],p[2],n[2],NULL); layout = "2"; value = out; break;
    case FN_multivariate_normal: code = rm_sampling_multivariate_normal(p[0],n[0],p[1],n[1],p[2],n[2],next_word,&s,NULL); layout = "2"; value = out; break;
    case FN_unit_sphere: code = rm_sampling_unit_sphere(p[0],n[0],next_word,&s,NULL); layout = "0"; value = out; break;
    case FN_unit_ball: code = rm_sampling_unit_ball(p[0],n[0],next_word,&s,NULL); layout = "0"; value = out; break;
    case FN_gamma: code = rm_sampling_gamma(d[0],d[1],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_beta: code = rm_sampling_beta(d[0],d[1],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_chi_squared: code = rm_sampling_chi_squared(d[0],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_student_t: code = rm_sampling_student_t(d[0],next_word,&s,&out,NULL); layout = "v"; value = out; break;
    case FN_dirichlet: code = rm_sampling_dirichlet(p[0],n[0],p[1],n[1],next_word,&s,NULL); layout = "1"; value = out; break;
    case FN_fisher_f: code = rm_sampling_fisher_f(d[0],d[1],&out,next_word,&s,NULL); layout = "v"; value = out; break;
    case FN_poisson: code = rm_sampling_poisson(d[0],&ui,next_word,&s,NULL); layout = "v"; value = (double)ui; break;
    case FN_binomial: code = rm_sampling_binomial(u[0],d[1],&ui,next_word,&s,NULL); layout = "v"; value = (double)ui; break;
    case FN_bernoulli: code = rm_sampling_bernoulli(d[0],next_word,&s,&bi,NULL); layout = "v"; value = (double)bi; break;
    case FN_bernoulli_ratio: code = rm_sampling_bernoulli_ratio(u[0],u[1],next_word,&s,&bi,NULL); layout = "v"; value = (double)bi; break;
    case FN_geometric: code = rm_sampling_geometric(d[0],next_word,&s,&ui,NULL); layout = "v"; value = (double)ui; break;
    case FN_hypergeometric: code = rm_sampling_hypergeometric(u[0],u[1],u[2],&ui,next_word,&s,NULL); layout = "v"; value = (double)ui; break;
    case FN_multinomial: code = rm_sampling_multinomial(u[0],p[1],n[1],p[2],n[2],next_word,&s,NULL); layout = "2"; value = out; break;
    case FN_stratified: code = rm_sampling_stratified(p[0],n[0],next_word,&s,NULL); layout = "0"; value = out; break;
    case FN_latin_hypercube: code = rm_sampling_latin_hypercube(u[0],p[1],n[1],p[2],n[2],next_word,&s,NULL); layout = "1"; value = out; break;
    case FN_latin_hypercube_centred: code = rm_sampling_latin_hypercube_centred(u[0],p[1],n[1],p[2],n[2],next_word,&s,NULL); layout = "1"; value = out; break;
    case FN_jittered_grid: code = rm_sampling_jittered_grid((uint32_t)u[0],u[1],p[2],n[2],next_word,&s,NULL); layout = "2"; value = out; break;
    case FN_choose_sorted: code = rm_sampling_choose_sorted(u[0],p[1],n[1],next_word,&s,NULL); layout = "1"; value = out; break;
    case FN_reservoir_offer: code = rm_sampling_reservoir_offer(p[0],n[0],&u[1],u[2],next_word,&s,NULL); layout = "01"; value = out; break;
    case FN_reservoir_skip_start: code = rm_sampling_reservoir_skip_start(u[0],&out,next_word,&s,NULL); layout = "v"; value = out; break;
    case FN_reservoir_skip_next: code = rm_sampling_reservoir_skip_next(u[0],&d[1],&ui,&slot,next_word,&s,NULL); layout = "w1vt"; value = (double)ui; break;
    case FN_weighted_reservoir_offer: code = rm_sampling_weighted_reservoir_offer(p[0],n[0],p[1],n[1],&u[2],u[3],d[4],next_word,&s,NULL); layout = "012"; value = out; break;
    } }
    if (s.exhausted != 0) { code = RM_SAMPLING_UNKNOWN_ERROR; }
    (void)finish(code, value); if (code == 0) { render(layout, p, n, d, u, value, slot, kinds); }
    for (size_t i = 0; i < argc; ++i) { free(p[i]); }
    return &result;
}
#define DDDDR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, double a1, double a2, double a3, XLOPER12 * a4); XLOPER12 * WINAPI xll_##name(double a0, double a1, double a2, double a3, XLOPER12 * a4) { const struct argument a[] = {{a0, NULL}, {a1, NULL}, {a2, NULL}, {a3, NULL}, {0, a4}}; return invoke(FN_##name, "DDDDR", a); }
#define DDR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, double a1, XLOPER12 * a2); XLOPER12 * WINAPI xll_##name(double a0, double a1, XLOPER12 * a2) { const struct argument a[] = {{a0, NULL}, {a1, NULL}, {0, a2}}; return invoke(FN_##name, "DDR", a); }
#define DR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1); XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1) { const struct argument a[] = {{a0, NULL}, {0, a1}}; return invoke(FN_##name, "DR", a); }
#define FFFR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3) { const struct argument a[] = {{0, a0}, {0, a1}, {0, a2}, {0, a3}}; return invoke(FN_##name, "FFFR", a); }
#define FFR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, XLOPER12 * a2); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, XLOPER12 * a2) { const struct argument a[] = {{0, a0}, {0, a1}, {0, a2}}; return invoke(FN_##name, "FFR", a); }
#define FI(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1) { const struct argument a[] = {{0, a0}, {0, a1}}; return invoke(FN_##name, "FI", a); }
#define FIIJJ(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3, XLOPER12 * a4); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3, XLOPER12 * a4) { const struct argument a[] = {{0, a0}, {0, a1}, {0, a2}, {0, a3}, {0, a4}}; return invoke(FN_##name, "FIIJJ", a); }
#define FR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1) { const struct argument a[] = {{0, a0}, {0, a1}}; return invoke(FN_##name, "FR", a); }
#define FZF(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, double a1, XLOPER12 * a2); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, double a1, XLOPER12 * a2) { const struct argument a[] = {{0, a0}, {a1, NULL}, {0, a2}}; return invoke(FN_##name, "FZF", a); }
#define IFZUDR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, double a2, double a3, double a4, XLOPER12 * a5); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, double a2, double a3, double a4, XLOPER12 * a5) { const struct argument a[] = {{0, a0}, {0, a1}, {a2, NULL}, {a3, NULL}, {a4, NULL}, {0, a5}}; return invoke(FN_##name, "IFZUDR", a); }
#define IIJJ(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3) { const struct argument a[] = {{0, a0}, {0, a1}, {0, a2}, {0, a3}}; return invoke(FN_##name, "IIJJ", a); }
#define IJUR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, double a2, XLOPER12 * a3); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, XLOPER12 * a1, double a2, XLOPER12 * a3) { const struct argument a[] = {{0, a0}, {0, a1}, {a2, NULL}, {0, a3}}; return invoke(FN_##name, "IJUR", a); }
#define IUUR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, double a1, double a2, XLOPER12 * a3); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0, double a1, double a2, XLOPER12 * a3) { const struct argument a[] = {{0, a0}, {a1, NULL}, {a2, NULL}, {0, a3}}; return invoke(FN_##name, "IUUR", a); }
#define KZFR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, double a1, XLOPER12 * a2, XLOPER12 * a3); XLOPER12 * WINAPI xll_##name(double a0, double a1, XLOPER12 * a2, XLOPER12 * a3) { const struct argument a[] = {{a0, NULL}, {a1, NULL}, {0, a2}, {0, a3}}; return invoke(FN_##name, "KZFR", a); }
#define R(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 * a0); XLOPER12 * WINAPI xll_##name(XLOPER12 * a0) { const struct argument a[] = {{0, a0}}; return invoke(FN_##name, "R", a); }
#define U(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0); XLOPER12 * WINAPI xll_##name(double a0) { const struct argument a[] = {{a0, NULL}}; return invoke(FN_##name, "U", a); }
#define UDR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, double a1, XLOPER12 * a2); XLOPER12 * WINAPI xll_##name(double a0, double a1, XLOPER12 * a2) { const struct argument a[] = {{a0, NULL}, {a1, NULL}, {0, a2}}; return invoke(FN_##name, "UDR", a); }
#define UFIR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3); XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3) { const struct argument a[] = {{a0, NULL}, {0, a1}, {0, a2}, {0, a3}}; return invoke(FN_##name, "UFIR", a); }
#define UIR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1, XLOPER12 * a2); XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1, XLOPER12 * a2) { const struct argument a[] = {{a0, NULL}, {0, a1}, {0, a2}}; return invoke(FN_##name, "UIR", a); }
#define UR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1); XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1) { const struct argument a[] = {{a0, NULL}, {0, a1}}; return invoke(FN_##name, "UR", a); }
#define UUR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, double a1, XLOPER12 * a2); XLOPER12 * WINAPI xll_##name(double a0, double a1, XLOPER12 * a2) { const struct argument a[] = {{a0, NULL}, {a1, NULL}, {0, a2}}; return invoke(FN_##name, "UUR", a); }
#define UUUR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, double a1, double a2, XLOPER12 * a3); XLOPER12 * WINAPI xll_##name(double a0, double a1, double a2, XLOPER12 * a3) { const struct argument a[] = {{a0, NULL}, {a1, NULL}, {a2, NULL}, {0, a3}}; return invoke(FN_##name, "UUUR", a); }
#define ZFJR(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3); XLOPER12 * WINAPI xll_##name(double a0, XLOPER12 * a1, XLOPER12 * a2, XLOPER12 * a3) { const struct argument a[] = {{a0, NULL}, {0, a1}, {0, a2}, {0, a3}}; return invoke(FN_##name, "ZFJR", a); }
#define UDF(name, id, shape, args, help) shape(name)
#include "udf_list.h"
#undef UDF
struct registration { const char *procedure; const char *type; const char *name; const char *args; const char *help; };
#define TYPE_DDDDR "QBBBBQ$"
#define TYPE_DDR "QBBQ$"
#define TYPE_DR "QBQ$"
#define TYPE_FFFR "QQQQQ$"
#define TYPE_FFR "QQQQ$"
#define TYPE_FI "QQQ$"
#define TYPE_FIIJJ "QQQQQQ$"
#define TYPE_FR "QQQ$"
#define TYPE_FZF "QQBQ$"
#define TYPE_IFZUDR "QQQBBBQ$"
#define TYPE_IIJJ "QQQQQ$"
#define TYPE_IJUR "QQQBQ$"
#define TYPE_IUUR "QQBBQ$"
#define TYPE_KZFR "QBBQQ$"
#define TYPE_R "QQ$"
#define TYPE_U "QB$"
#define TYPE_UDR "QBBQ$"
#define TYPE_UFIR "QBQQQ$"
#define TYPE_UIR "QBQQ$"
#define TYPE_UR "QBQ$"
#define TYPE_UUR "QBBQ$"
#define TYPE_UUUR "QBBBQ$"
#define TYPE_ZFJR "QBQQQ$"
#define UDF(name, id, shape, args, help) {"xll_" #name, TYPE_##shape, "SAMPLING." #id, args, help},
static const struct registration registrations[] = {
#include "udf_list.h"
};
#undef UDF
static void text(XLOPER12 *out, XCHAR *buffer, const char *input) {
    size_t n = strlen(input); if (n > 255) { n = 255; }
    buffer[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)input[i]; }
    out->xltype = xltypeStr; out->val.str = buffer;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC proc = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof proc == sizeof callback, "Windows function pointer size"); memcpy((void *)&callback, (const void *)&proc, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int success = 1;
    for (size_t i = 0; i < sizeof registrations / sizeof registrations[0]; ++i) {
        const struct registration *r = &registrations[i];
        const char *strings[] = {"", r->procedure, r->type, r->name, r->args, "", "ricemath sampling", "", "", r->help, r->args};
        XLOPER12 values[11] = {0}; XLOPER12 registered = {0}; XLOPER12 *args[11]; XCHAR buffers[11][256];
        for (size_t j = 0; j < 11; ++j) { text(&values[j], buffers[j], strings[j]); }
        values[0] = module; values[5].xltype = xltypeInt; values[5].val.w = 1;
        for (size_t j = 0; j < 11; ++j) { args[j] = &values[j]; }
        if (excel12v(xlfRegister, &registered, 11, args) != xlretSuccess || registered.xltype != xltypeNum) { success = 0; }
    }
    XLOPER12 *owned[] = {&module}; (void)excel12v(xlFree, NULL, 1, owned); return success;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 * WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 * WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || !((action->xltype == xltypeInt && action->val.w == 1) || (action->xltype == xltypeNum && action->val.num == 1))) { return finish(RM_SAMPLING_UNKNOWN_ERROR, 0); }
    text(&result, name, "ricemath sampling"); return &result;
}
