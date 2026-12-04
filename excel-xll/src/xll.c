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
    if (!(x >= 0 && x < 0x1p64) || floor(x) != x) { return 0; }
    *out = (uint64_t)x; return 1;
}
static int copy_range(const XLOPER12 *value, void **data, size_t *length, int narrow) {
    if ((value->xltype & ~(uint32_t)(xlbitXLFree | xlbitDLLFree)) != xltypeMulti || value->val.array.rows <= 0 || value->val.array.columns <= 0 || value->val.array.lparray == NULL) { return RM_SAMPLING_INVALID_INPUT; }
    size_t n = (size_t)value->val.array.rows * (size_t)value->val.array.columns;
    size_t width = narrow != 0 ? sizeof(uint32_t) : sizeof(uint64_t);
    if (n > SIZE_MAX / width) { return RM_SAMPLING_INVALID_INPUT; }
    *data = malloc(n * width); *length = n;
    if (*data == NULL) { return RM_SAMPLING_UNKNOWN_ERROR; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i]; uint64_t word = 0;
        if (cell->xltype != xltypeNum || !integer(cell->val.num, &word) || (narrow != 0 && word > UINT32_MAX)) { return RM_SAMPLING_INVALID_INPUT; }
        if (narrow != 0) { ((uint32_t *)*data)[i] = (uint32_t)word; }
        else { ((uint64_t *)*data)[i] = word; }
    }
    return 0;
}
static int read_range(XLOPER12 *input, void **data, size_t *length, int narrow) {
    XLOPER12 value = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (excel12v(xlCoerce, &value, 2, args) != xlretSuccess) { return RM_SAMPLING_UNKNOWN_ERROR; }
    int code = copy_range(&value, data, length, narrow);
    XLOPER12 *owned[] = {&value}; (void)excel12v(xlFree, NULL, 1, owned); return code;
}
struct source { const uint64_t *words; size_t length; size_t position; int exhausted; };
static uint64_t next_word(void *context) {
    struct source *s = context;
    if (s->position >= s->length) { s->exhausted = 1; return 0; }
    return s->words[s->position++];
}
static XLOPER12 *shape_open(double bits) {
    uint64_t word = 0; double out = 0;
    int32_t code = integer(bits, &word) ? rm_sampling_uniform_open(word, &out, NULL) : RM_SAMPLING_INVALID_INPUT;
    return finish(code, out);
}
static XLOPER12 *sample(double bound, XLOPER12 *rng, int below) {
    uint64_t n = 0; double out = 0; void *words = NULL; size_t length = 0;
    if (below != 0 && !integer(bound, &n)) { return finish(RM_SAMPLING_INVALID_INPUT, 0); }
    int32_t code = read_range(rng, &words, &length, 0);
    if (code == 0) {
        struct source s = {words, length, 0, 0};
        if (below != 0) { uint64_t index = 0; code = rm_sampling_uniform_below(n, next_word, &s, &index, NULL); out = (double)index; }
        else { code = rm_sampling_uniform_fine(next_word, &s, &out, NULL); }
        if (s.exhausted != 0) { code = RM_SAMPLING_UNKNOWN_ERROR; }
    }
    free(words); return finish(code, out);
}
static XLOPER12 *shape_fine(XLOPER12 *rng) { return sample(0, rng, 0); }
static XLOPER12 *shape_below(double n, XLOPER12 *rng) { return sample(n, rng, 1); }
static XLOPER12 *shape_alias(XLOPER12 *weights, XLOPER12 *threshold, XLOPER12 *alias, XLOPER12 *work) {
    XLOPER12 *inputs[] = {weights, threshold, alias, work}; void *data[4] = {NULL}; size_t lengths[4] = {0};
    int32_t code = 0; uint64_t total = 0;
    for (size_t i = 0; i < 4 && code == 0; ++i) { code = read_range(inputs[i], &data[i], &lengths[i], i >= 2); }
    if (code == 0 && (lengths[1] > 5461 || lengths[2] > 5461 || lengths[3] > 5461)) { code = RM_SAMPLING_INVALID_INPUT; }
    if (code == 0) { code = rm_sampling_alias_build(data[0], lengths[0], data[1], lengths[1], data[2], lengths[2], data[3], lengths[3], &total, NULL); }
    (void)finish(code, 0);
    if (code == 0) {
        size_t count = 1; output[0].xltype = xltypeNum; output[0].val.num = (double)total;
        for (size_t j = 1; j < 4; ++j) {
            for (size_t i = 0; i < lengths[j] && count < 16384; ++i) {
                output[count].xltype = xltypeNum; output[count++].val.num = j == 1 ? (double)((uint64_t *)data[j])[i] : (double)((uint32_t *)data[j])[i];
            }
        }
        result.xltype = xltypeMulti; result.val.array.lparray = output; result.val.array.rows = 1; result.val.array.columns = (int32_t)count;
    }
    for (size_t i = 0; i < 4; ++i) { free(data[i]); }
    return &result;
}
#define OPEN(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double bits); XLOPER12 * WINAPI xll_##name(double bits) { return shape_open(bits); }
#define FINE(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 *rng); XLOPER12 * WINAPI xll_##name(XLOPER12 *rng) { return shape_fine(rng); }
#define BELOW(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(double n, XLOPER12 *rng); XLOPER12 * WINAPI xll_##name(double n, XLOPER12 *rng) { return shape_below(n, rng); }
#define ALIAS(name) __declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 *w, XLOPER12 *t, XLOPER12 *a, XLOPER12 *s); XLOPER12 * WINAPI xll_##name(XLOPER12 *w, XLOPER12 *t, XLOPER12 *a, XLOPER12 *s) { return shape_alias(w, t, a, s); }
#define UDF(name, id, shape, args, help) shape(name)
#include "udf_list.h"
#undef UDF
struct registration { const char *procedure; const char *type; const char *name; const char *args; const char *help; };
#define TYPE_OPEN "QB$"
#define TYPE_FINE "QQ$"
#define TYPE_BELOW "QBQ$"
#define TYPE_ALIAS "QQQQQ$"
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
