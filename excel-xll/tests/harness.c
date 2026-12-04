/* Given the registered XLL, compare UDF outputs to the linked C API. */
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <winnls.h>
#include "ricemath_sampling.h"
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
_Static_assert(xlFree == 0x4000 && xlCoerce == 0x4002 && xlGetName == 0x4009, "special callback numbers");
static int failures;
static unsigned registered[4];
static const char *const names[] = {"SAMPLING.UNIFORM_OPEN", "SAMPLING.UNIFORM_FINE", "SAMPLING.UNIFORM_BELOW", "SAMPLING.ALIAS_BUILD"};
static const char *const procedures[] = {"xll_uniform_open", "xll_uniform_fine", "xll_uniform_below", "xll_alias_build"};
static const char *const types[] = {"QB$", "QQ$", "QBQ$", "QQQQQ$"};
static int text_is(const XLOPER12 *x, const char *s) {
    size_t n = strlen(s);
    if (x->xltype != xltypeStr || x->val.str == NULL || x->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (x->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR path[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = path; return xlretSuccess; }
    if (fn == xlFree) { return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 11) { ++failures; return 1; }
    for (size_t i = 0; i < 4; ++i) {
        if (text_is(args[3], names[i])) {
            ++registered[i];
            if (!text_is(args[1], procedures[i]) || !text_is(args[2], types[i]) || !text_is(args[6], "ricemath sampling")) { ++failures; }
            out->xltype = xltypeNum; out->val.num = (double)(i + 1); return xlretSuccess;
        }
    }
    ++failures; return 1;
}
static uint64_t next_word(void *ctx) { (void)ctx; return UINT64_C(1) << 63; }
static void check_num(const XLOPER12 *x, double expected) {
    if (x == NULL || x->xltype != xltypeNum) { ++failures; return; }
    uint64_t actual = 0; uint64_t wanted = 0;
    memcpy(&actual, &x->val.num, sizeof actual); memcpy(&wanted, &expected, sizeof wanted);
    if (actual != wanted) { ++failures; }
}
static void check_error(const XLOPER12 *x, int error) {
    if (x == NULL || x->xltype != xltypeErr || x->val.err != error) { ++failures; }
}
static void load(void *out, size_t size, HMODULE dll, const char *symbol) {
    FARPROC proc = GetProcAddress(dll, symbol);
    if (proc == NULL || size != sizeof proc) { exit(2); }
    memcpy(out, (const void *)&proc, size);
}
typedef int (WINAPI *lifecycle)(void);
typedef XLOPER12 * (WINAPI *scalar)(double);
typedef XLOPER12 * (WINAPI *range)(XLOPER12 *);
typedef XLOPER12 * (WINAPI *bound)(double, XLOPER12 *);
typedef XLOPER12 * (WINAPI *table)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
static void test_alias(table build);
static void test_edges(scalar open, range fine, bound below, table build) {
    XLOPER12 cells[2] = {{.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
    XLOPER12 rng = {.val.array = {cells, 2, 1}, .xltype = xltypeMulti};
    check_error(open(0x1p64), xlerrNum); check_error(open(0.5), xlerrNum);
    check_error(below(-1, &rng), xlerrNum); check_error(fine(&rng), xlerrValue);
    check_error(build(&rng, &rng, &rng, &rng), xlerrNum);
    rng.val.array.rows = 0; check_error(fine(&rng), xlerrNum);
    XLOPER12 bad = {.xltype = xltypeErr};
    XLOPER12 malformed = {.val.array = {&bad, 1, 1}, .xltype = xltypeMulti}; check_error(fine(&malformed), xlerrNum);
}
static void test_udfs(HMODULE dll) {
    /* Windows FARPROC conversions preserve the exported function pointer representation. */
#define LOAD(type, variable, symbol) type variable; load((void *)&(variable), sizeof(variable), dll, (symbol))
    LOAD(lifecycle, open, "xlAutoOpen"); LOAD(lifecycle, close, "xlAutoClose");
    LOAD(scalar, uniform_open, "xll_uniform_open"); LOAD(range, fine, "xll_uniform_fine");
    LOAD(bound, below, "xll_uniform_below"); LOAD(table, build, "xll_alias_build");
    if (open() != 1) { ++failures; }
    for (size_t i = 0; i < 4; ++i) { if (registered[i] != 1) { ++failures; } }
    XLOPER12 cells[2] = {{.val.num = 0x1p63, .xltype = xltypeNum}, {.val.num = 0x1p63, .xltype = xltypeNum}};
    XLOPER12 rng = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    double expected = 0; uint64_t integer = 0;
    if (rm_sampling_uniform_open(UINT64_C(1) << 63, &expected, NULL) != 0) { ++failures; }
    check_num(uniform_open(0x1p63), expected); check_error(uniform_open(-1), xlerrNum);
    if (rm_sampling_uniform_fine(next_word, NULL, &expected, NULL) != 0) { ++failures; }
    check_num(fine(&rng), expected);
    if (rm_sampling_uniform_below(7, next_word, NULL, &integer, NULL) != 0) { ++failures; }
    check_num(below(7, &rng), (double)integer); check_error(below(0, &rng), xlerrNum);
    cells[0].val.num = -1; check_error(fine(&rng), xlerrNum);
    test_alias(build); test_edges(uniform_open, fine, below, build);
    if (close() != 1) { ++failures; }
}
static void test_alias(table build) {
    XLOPER12 cells[2] = {{.val.num = 1, .xltype = xltypeNum}, {.val.num = 3, .xltype = xltypeNum}};
    XLOPER12 rng = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    const uint64_t weights[] = {1, 3}; uint64_t threshold[2] = {1, 3}; uint64_t total = 0; uint32_t alias[2] = {1, 3}; uint32_t work[2] = {1, 3};
    if (rm_sampling_alias_build(weights, 2, threshold, 2, alias, 2, work, 2, &total, NULL) != 0) { ++failures; }
    XLOPER12 *result = build(&rng, &rng, &rng, &rng);
    if (result == NULL || result->xltype != xltypeMulti || result->val.array.rows != 1 || result->val.array.columns != 7) { ++failures; }
    else {
        check_num(&result->val.array.lparray[0], (double)total);
        for (size_t i = 0; i < 2; ++i) {
            check_num(&result->val.array.lparray[1 + i], (double)threshold[i]);
            check_num(&result->val.array.lparray[3 + i], (double)alias[i]);
            check_num(&result->val.array.lparray[5 + i], (double)work[i]);
        }
    }
    cells[0].val.num = -1; check_error(build(&rng, &rng, &rng, &rng), xlerrNum);
}
#include "replay.c"
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 2; }
    test_udfs(dll);
    failures += replay(dll, argc > 2 ? argv[2] : NULL);
    if (FreeLibrary(dll) == 0) { ++failures; }
    (void)printf("XLL: four registrations and UDF valid/invalid checks: %d failures\n", failures);
    return failures == 0 ? 0 : 1;
}
