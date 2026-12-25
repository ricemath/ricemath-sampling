/* Given the registered XLL, compare UDF outputs to the linked C API. */
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <fileapi.h>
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
#define UDF(name, id, shape, args, help) "SAMPLING." #id,
static const char *const names[] = {
#include "udf_list.h"
};
#undef UDF
#define UDF(name, id, shape, args, help) "xll_" #name,
static const char *const procedures[] = {
#include "udf_list.h"
};
#undef UDF
#define UDF(name, id, shape, args, help) #shape,
static const char *const shapes[] = {
#include "udf_list.h"
};
#undef UDF
static unsigned registered[sizeof names / sizeof names[0]];
static int type_is(const XLOPER12 *x, const char *shape) { char type[16] = "Q"; size_t n = strlen(shape);
    for (size_t i = 0; i < n; ++i) { type[i + 1] = strchr("DUZK", shape[i]) != NULL ? 'B' : 'Q'; }
    type[n + 1] = '$'; type[n + 2] = '\0';
    if (x->xltype != xltypeStr || x->val.str[0] != n + 2) { return 0; }
    for (size_t i = 0; i < n + 2; ++i) { if (x->val.str[i + 1] != (unsigned char)type[i]) { return 0; } } return 1;
}
static int text_is(const XLOPER12 *x, const char *s) { size_t n = strlen(s);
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
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (text_is(args[3], names[i])) {
            ++registered[i];
            if (!text_is(args[1], procedures[i]) || !type_is(args[2], shapes[i]) || !text_is(args[6], "ricemath sampling")) { ++failures; }
            if (strcmp(procedures[i], "xll_latin_hypercube_centred") == 0 && !text_is(args[9], "Deprecated: use SAMPLING.LATIN_HYPERCUBE_CENTERED. Dimensionless inputs and output; rng contains u64 words in worksheet row order.")) { ++failures; }
            out->xltype = xltypeNum; out->val.num = (double)(i + 1); return xlretSuccess;
        }
    }
    ++failures; return 1;
}
static uint64_t next_word(void *ctx) { (void)ctx; return UINT64_C(1) << 52; }
static void check_num(const XLOPER12 *x, double expected) { if (x == NULL || x->xltype != xltypeNum) { ++failures; return; }
    uint64_t actual = 0; uint64_t wanted = 0;
    memcpy(&actual, &x->val.num, sizeof actual); memcpy(&wanted, &expected, sizeof wanted);
    if (actual != wanted) { ++failures; }
}
static void check_error(const XLOPER12 *x, int error) { if (x == NULL || x->xltype != xltypeErr || x->val.err != error) { ++failures; }
}
static void load(void *out, size_t size, HMODULE dll, const char *symbol) { FARPROC proc = GetProcAddress(dll, symbol);
    if (proc == NULL || size != sizeof proc) { exit(2); }
    memcpy(out, (const void *)&proc, size);
}
typedef int (WINAPI *lifecycle)(void);
typedef XLOPER12 * (WINAPI *scalar)(double);
typedef XLOPER12 * (WINAPI *range)(XLOPER12 *);
typedef XLOPER12 * (WINAPI *bound)(double, XLOPER12 *);
typedef XLOPER12 * (WINAPI *table)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
static void test_alias(table build);
static void test_edges(scalar open, range fine, bound below, table build) { XLOPER12 cells[2] = {{.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
    XLOPER12 rng = {.val.array = {cells, 2, 1}, .xltype = xltypeMulti};
    check_error(open(0x1p53 + 2), xlerrNum); check_error(open(0x1p64), xlerrNum); check_error(open(0.5), xlerrNum);
    check_error(below(-1, &rng), xlerrNum); check_error(fine(&rng), xlerrValue);
    check_error(build(&rng, &rng, &rng, &rng), xlerrNum);
    rng.val.array.rows = 0; check_error(fine(&rng), xlerrValue);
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
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) { if (registered[i] != 1) { ++failures; } }
    uint64_t word = UINT64_C(1) << 52; XLOPER12 cells[2] = {{.xltype = xltypeNum}, {.xltype = xltypeNum}};
    memcpy(&cells[0].val.num, &word, sizeof word); memcpy(&cells[1].val.num, &word, sizeof word);
    XLOPER12 rng = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    double expected = 0; uint64_t integer = 0;
    if (rm_sampling_uniform_open(UINT64_C(1) << 52, &expected, NULL) != 0) { ++failures; }
    check_num(uniform_open(0x1p52), expected); check_error(uniform_open(-1), xlerrNum);
    if (rm_sampling_uniform_fine(next_word, NULL, &expected, NULL) != 0) { ++failures; }
    check_num(fine(&rng), expected);
    if (rm_sampling_uniform_below(7, next_word, NULL, &integer, NULL) != 0) { ++failures; }
    check_num(below(7, &rng), (double)integer); check_error(below(0, &rng), xlerrNum);
    XLOPER12 bad_cell = {.xltype = xltypeStr};
    XLOPER12 bad_rng = {.val.array = {&bad_cell, 1, 1}, .xltype = xltypeMulti}; check_error(fine(&bad_rng), xlerrNum);
    test_alias(build); test_edges(uniform_open, fine, below, build);
    if (close() != 1) { ++failures; }
}
static void test_alias(table build) { XLOPER12 cells[2] = {{.val.num = 1, .xltype = xltypeNum}, {.val.num = 3, .xltype = xltypeNum}};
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
/* Replay helpers are expanded here so the fixed gate needs only one test include. */
/* Given R records, replay every representable f64 call through its exported pointer. */
struct replay_arg { double number; XLOPER12 range; };
static XLOPER12 replay_cells[7][16384];
static int unavailable(uint64_t word) { return word > UINT64_C(9007199254740992); }
static double decoded(uint64_t word) { double value = 0; memcpy(&value, &word, sizeof value); return value; }
static XLOPER12 *replay_call(size_t fn, FARPROC proc, struct replay_arg *a) {
#define CALL_DDDDR { typedef XLOPER12 * (WINAPI *entry)(double,double,double,double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,a[1].number,a[2].number,a[3].number,&a[4].range); }
#define CALL_DDR { typedef XLOPER12 * (WINAPI *entry)(double,double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,a[1].number,&a[2].range); }
#define CALL_DR { typedef XLOPER12 * (WINAPI *entry)(double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,&a[1].range); }
#define CALL_FFFR { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,&a[1].range,&a[2].range,&a[3].range); }
#define CALL_FFR { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,&a[1].range,&a[2].range); }
#define CALL_FI { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,&a[1].range); }
#define CALL_FIIJJ { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,&a[1].range,&a[2].range,&a[3].range,&a[4].range); }
#define CALL_FR { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,&a[1].range); }
#define CALL_FZF { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,a[1].number,&a[2].range); }
#define CALL_IFZUDR { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,XLOPER12 *,double,double,double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,&a[1].range,a[2].number,a[3].number,a[4].number,&a[5].range); }
#define CALL_IIJJ { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,&a[1].range,&a[2].range,&a[3].range); }
#define CALL_IJUR { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,XLOPER12 *,double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,&a[1].range,a[2].number,&a[3].range); }
#define CALL_IUUR { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *,double,double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range,a[1].number,a[2].number,&a[3].range); }
#define CALL_KZFR { typedef XLOPER12 * (WINAPI *entry)(double,double,XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,a[1].number,&a[2].range,&a[3].range); }
#define CALL_R { typedef XLOPER12 * (WINAPI *entry)(XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(&a[0].range); }
#define CALL_U { typedef XLOPER12 * (WINAPI *entry)(double); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number); }
#define CALL_UDR { typedef XLOPER12 * (WINAPI *entry)(double,double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,a[1].number,&a[2].range); }
#define CALL_UFIR { typedef XLOPER12 * (WINAPI *entry)(double,XLOPER12 *,XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,&a[1].range,&a[2].range,&a[3].range); }
#define CALL_UIR { typedef XLOPER12 * (WINAPI *entry)(double,XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,&a[1].range,&a[2].range); }
#define CALL_UR { typedef XLOPER12 * (WINAPI *entry)(double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,&a[1].range); }
#define CALL_UUR { typedef XLOPER12 * (WINAPI *entry)(double,double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,a[1].number,&a[2].range); }
#define CALL_UUUR { typedef XLOPER12 * (WINAPI *entry)(double,double,double,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,a[1].number,a[2].number,&a[3].range); }
#define CALL_ZFJR { typedef XLOPER12 * (WINAPI *entry)(double,XLOPER12 *,XLOPER12 *,XLOPER12 *); entry f; memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0].number,&a[1].range,&a[2].range,&a[3].range); }
    switch (fn) {
#define UDF(name, id, shape, args, help) case __COUNTER__: CALL_##shape
#include "udf_list.h"
#undef UDF
    default: return NULL;
    }
}
static int range_arg(struct replay_arg *a, size_t at, const uint64_t *raw, size_t n, char kind) { if (n > 16384) { return -1; } int skip = 0;
    for (size_t i = 0; i < n; ++i) {
        int bits = kind == 'F' || kind == 'R' || kind == 'J'; skip |= !bits && unavailable(raw[i]);
        replay_cells[at][i].xltype = xltypeNum; replay_cells[at][i].val.num = bits ? decoded(raw[i]) : (double)raw[i];
    }
    a[at].range.xltype = xltypeMulti; a[at].range.val.array.lparray = replay_cells[at]; a[at].range.val.array.rows = n == 0 ? 0 : 1; a[at].range.val.array.columns = (int32_t)n; return skip;
}
static int zero_arg(struct replay_arg *a, size_t at, size_t n, char kind) { static const uint64_t zeros[16384] = {0}; return range_arg(a, at, zeros, n, kind);
}
static size_t slots(const char *text, uint64_t *raw) { if (strcmp(text, "-") == 0) { return 0; } size_t n = 0; char *end = NULL;
    while (*text != '\0' && n < 32768) { raw[n++] = strtoull(text, &end, 16); if (end == text || (*end != ',' && *end != '\0')) { return SIZE_MAX; } text = *end == ',' ? end + 1 : end; }
    return *text == '\0' ? n : SIZE_MAX;
}
/* Lists carry numeric lengths; integer payloads and words carry raw u64 bits. */
static int is_list(const char *name, size_t i) { if (strcmp(name, "alias_sample") == 0 || strcmp(name, "multivariate_normal") == 0 || strcmp(name, "weighted_reservoir_offer") == 0) { return i < 2; }
    if (strcmp(name, "multinomial") == 0) { return i == 1; }
    return i == 0 && (strcmp(name, "cholesky_lower") == 0 || strcmp(name, "dirichlet") == 0 || strcmp(name, "reservoir_offer") == 0);
}
static size_t buffer_length(const char *name, size_t i, const struct replay_arg *a, const uint64_t *raw, size_t length, size_t *pos) { if (strcmp(name, "dirichlet") == 0 && i == 1) { return (size_t)a[0].range.val.array.columns; }
    if ((strcmp(name, "latin_hypercube") == 0 || strcmp(name, "latin_hypercube_centred") == 0 || strcmp(name, "latin_hypercube_centered") == 0) && i == 2) { return (size_t)a[0].number; }
    if (strcmp(name, "cholesky_lower") == 0 && i == 2 && *pos == length) { return (size_t)(a[1].number * a[1].number); }
    if (strcmp(name, "jittered_grid") == 0 && i == 2) {
        size_t n = 1; for (size_t j = 0; j < (size_t)a[1].number && n <= 16384; ++j) { n *= (size_t)a[0].number; } return n * (size_t)a[1].number;
    }
    if (*pos >= length) { return SIZE_MAX; } double n = decoded(raw[(*pos)++]); return n >= 0 && n <= 16384 ? (size_t)n : SIZE_MAX;
}
static int buffer_arg(const char *name, size_t i, struct replay_arg *a, const uint64_t *raw, size_t length, size_t *pos, char kind) { if (strstr(name, "alias_") == name && strcmp(name, "alias_sample") != 0) { *pos = length; return i == 0 ? range_arg(a, i, raw, length, kind) : zero_arg(a, i, length, kind); }
    size_t n = buffer_length(name, i, a, raw, length, pos); if (n > 16384) { return -1; }
    if (!is_list(name, i)) { return zero_arg(a, i, n, kind); }
    if (n > length - *pos) { return -1; } int skip = range_arg(a, i, raw + *pos, n, kind); *pos += n; return skip;
}
static int arguments(size_t fn, const uint64_t *raw, size_t length, struct replay_arg *a) { const char *name = (procedures[fn] + 4); const char *shape = shapes[fn]; size_t pos = 0; int skip = 0;
    for (size_t i = 0; shape[i] != '\0'; ++i) {
        char k = shape[i]; int part = 0;
        if (k == 'R') { part = range_arg(a, i, raw + pos, length - pos, k); pos = length; }
        else if (strchr("DUZK", k) != NULL) {
            if (pos >= length) { return -1; } uint64_t word = raw[pos++]; a[i].number = k == 'U' ? (double)word : decoded(word); part = k == 'U' && unavailable(word);
        } else { part = buffer_arg(name, i, a, raw, length, &pos, k); }
        if (part < 0) { return -1; } skip |= part;
    } return pos == length ? skip : -1;
}
static int integer_result(const char *name, size_t i, struct replay_arg *a) { if (strcmp(name, "alias_build") == 0) { return i <= (size_t)a[0].range.val.array.columns; }
    if (strcmp(name, "alias_build_float") == 0) { return i <= 2 * (size_t)a[0].range.val.array.columns; }
    if (strcmp(name, "alias_weights_from_float") == 0) { return i > 0; }
    if (strcmp(name, "weighted_reservoir_offer") == 0) { return i < (size_t)a[0].range.val.array.columns; }
    if (strcmp(name, "reservoir_skip_next") == 0) { return i > 0; }
    return strstr("|uniform_below|geometric|poisson|binomial|hypergeometric|multinomial|choose_sorted|reservoir_offer|", name) != NULL;
}
static int compare_result(XLOPER12 *got, const uint64_t *want, size_t n, int status, const char *name, struct replay_arg *a) { if (got == NULL) { return 1; }
    if (status != 0) { int kind = status % 256; return got->xltype != xltypeErr || got->val.err != (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
    if (got->xltype != xltypeNum && got->xltype != xltypeMulti) { return 1; }
    size_t count = got->xltype == xltypeNum ? 1 : (size_t)got->val.array.columns;
    if (count != n) { return 1; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = got->xltype == xltypeNum ? got : &got->val.array.lparray[i]; uint64_t bits = 0;
        double expected = integer_result(name, i, a) ? (double)want[i] : decoded(want[i]); uint64_t expected_bits = 0;
        memcpy(&bits, &cell->val.num, sizeof bits); memcpy(&expected_bits, &expected, sizeof expected_bits);
        if (cell->xltype != xltypeNum || bits != expected_bits) { return 1; }
    } return 0;
}
static int replay_record(char **fields, HMODULE dll, size_t *replayed, size_t *skipped, size_t *other, int differences) { static uint64_t raw[32768]; static uint64_t want[32768];
        size_t fn = 0; while (fn < sizeof procedures / sizeof procedures[0] && strcmp(fields[2], (procedures[fn] + 4)) != 0) { ++fn; }
        if (fn == sizeof procedures / sizeof procedures[0]) { ++*other; return 0; }
        size_t n = slots(fields[4], raw); size_t nw = slots(fields[5], want); struct replay_arg a[7] = {0};
        int skip = n == SIZE_MAX || nw == SIZE_MAX ? -1 : arguments(fn, raw, n, a);
        if (skip > 0) { ++*skipped; return 0; }
        char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s", (procedures[fn] + 4)); FARPROC proc = GetProcAddress(dll, symbol);
        int bad = skip < 0 || proc == NULL;
        if (!bad) { bad = compare_result(replay_call(fn, proc, a), want, nw, (int)strtol(fields[6], NULL, 10), fields[2], a); } ++*replayed;
    if (bad && differences < 10) { (void)fprintf(stderr, "XLL difference: %s %s (parse %d)\n", fields[2], fields[3], skip); } return bad;
}
static int replay(HMODULE dll, const char *path) { FILE *file = path == NULL ? NULL : fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "missing XLL results file\n"); return 1; }
    size_t replayed = 0; size_t skipped = 0; size_t other = 0; size_t rows = 0; size_t end = SIZE_MAX; int differences = 0;
    static char line[1048576];
    if (unavailable(UINT64_C(9007199254740992)) || !unavailable(UINT64_C(9007199254740993)) || !unavailable(UINT64_MAX)) { ++differences; }
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (size_t)strtoull(line + 4, NULL, 10); break; }
        char *fields[8]; for (size_t i = 0; i < 8; ++i) { fields[i] = strtok(i == 0 ? line : NULL, " \r\n"); }
        if (fields[7] == NULL || strcmp(fields[0], "R") != 0) { ++differences; continue; } ++rows;
        if (strcmp(fields[1], "f64") != 0) { ++other; continue; }
        differences += replay_record(fields, dll, &replayed, &skipped, &other, differences);
    }
    if (rows != end || ferror(file)) { ++differences; } (void)fclose(file);
    (void)printf("XLL replay: %llu replayed, %llu integers above 2^53 skipped, %llu other precision/unregistered, %d differences\n", (unsigned long long)replayed, (unsigned long long)skipped, (unsigned long long)other, differences); return differences;
}
static double expected_buffer(char kind, const double *fd, const uint64_t *fi, const uint32_t *fj) { if (kind == 'F') { return fd[0]; } if (kind == 'J') { return (double)fj[0]; } return (double)fi[0];
}
static void prepare_valid(const char *shape, struct replay_arg *a, void **p, size_t *n, double *d, uint64_t *u, double fd[7][1], uint64_t fi[7][4096], uint32_t fj[7][1]) { static XLOPER12 cells[7][4096];
      for (size_t i = 0; i < strlen(shape); ++i) {
          n[i] = shape[i] == 'R' ? 4096 : 1; d[i] = 1; u[i] = 1; fd[i][0] = 1; fj[i][0] = 0;
          for (size_t j = 0; j < n[i]; ++j) {
              fi[i][j] = shape[i] == 'R' ? UINT64_C(1) << 52 : 1; cells[i][j].xltype = xltypeNum;
              if (shape[i] == 'R') { memcpy(&cells[i][j].val.num, &fi[i][j], sizeof cells[i][j].val.num); }
              else { cells[i][j].val.num = (double)fi[i][j]; }
          }
          p[i] = fi[i]; if (shape[i] == 'F') { p[i] = fd[i]; } if (shape[i] == 'J') { p[i] = fj[i]; cells[i][0].val.num = 0; }
          a[i].number = 1; a[i].range = (XLOPER12){.val.array = {cells[i], 1, (int32_t)n[i]}, .xltype = xltypeMulti};
      }
}
static void compare_valid(XLOPER12 *got, const char *layout, const char *shape, const double *d, const uint64_t *u, double fd[7][1], uint64_t fi[7][4096], uint32_t fj[7][1], double value, uint64_t slot) { size_t count = 0;
        for (size_t j = 0; layout[j] != '\0'; ++j) {
            char c = layout[j]; double v = value;
            if (c == 't') { v = (double)slot; } else if (c == 'w') { v = d[(size_t)(layout[++j] - '0')]; }
            else if (c != 'v') { size_t i = (size_t)(c - '0'); v = strchr("FIJ", shape[i]) != NULL ? expected_buffer(shape[i], fd[i], fi[i], fj[i]) : (double)u[i]; }
            if (got != NULL && got->xltype == xltypeMulti) { check_num(&got->val.array.lparray[count], v); } else { check_num(got, v); } ++count;
        }
        if (got != NULL && got->xltype == xltypeMulti && (size_t)got->val.array.columns != count) { ++failures; }
}
static void test_new_udfs(HMODULE dll) { struct replay_arg a[7] = {0};
    void *p[7]; size_t n[7]; double d[7]; uint64_t u[7];
    double fd[7][1]; uint64_t fi[7][4096]; uint32_t fj[7][1];
    double out = 0; uint64_t ui = 0; uint64_t slot = 0; uint32_t ki = 0; int32_t bi = 0; size_t zi = 0;
    for (size_t fn = 0; fn < sizeof procedures / sizeof procedures[0]; ++fn) {
        const char *shape = shapes[fn];
        prepare_valid(shape, a, p, n, d, u, fd, fi, fj);
        int32_t code = 0; double value = 0; const char *layout = "v";
        switch (fn) {
        case 0: code = rm_sampling_uniform_open(u[0],&out,NULL); value = out; layout = "v"; break; case 1: code = rm_sampling_uniform_fine(next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        case 2: code = rm_sampling_uniform_below(u[0],next_word,NULL,&ui,NULL); value = (double)ui; layout = "v"; break; case 3: code = rm_sampling_alias_build(p[0],n[0],p[1],n[1],p[2],n[2],p[3],n[3],&ui,NULL); value = (double)ui; layout = "v123"; break;
        case 4: code = rm_sampling_alias_sample(p[0],n[0],p[1],n[1],u[2],next_word,NULL,&zi,NULL); value = (double)zi; layout = "v"; break; case 5: code = rm_sampling_alias_weights_from_float(p[0],n[0],p[1],n[1],&ki,NULL); value = (double)ki; layout = "v1"; break;
        case 6: code = rm_sampling_alias_build_float(p[0],n[0],p[1],n[1],p[2],n[2],p[3],n[3],p[4],n[4],&ui,NULL); value = (double)ui; layout = "v1234"; break; case 7: code = rm_sampling_exponential(d[0],next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        case 8: code = rm_sampling_weibull(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break; case 9: code = rm_sampling_gumbel(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        case 10: code = rm_sampling_logistic(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break; case 11: code = rm_sampling_cauchy(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        case 12: code = rm_sampling_pareto(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break; case 13: code = rm_sampling_standard_normal(next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        case 14: code = rm_sampling_normal(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break; case 15: d[0] = 10; u[0] = 10; a[0].number = 10; code = rm_sampling_normal_tail(d[0],next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        case 16: d[0] = 0; u[0] = 0; a[0].number = 0; code = rm_sampling_normal_truncated(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break; case 17: d[0] = 0; u[0] = 0; a[0].number = 0; d[2] = 0; u[2] = 0; a[2].number = 0; code = rm_sampling_normal_between(d[0],d[1],d[2],d[3],next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        case 18: code = rm_sampling_cholesky_lower(p[0],n[0],u[1],p[2],n[2],NULL); value = out; layout = "2"; break; case 19: code = rm_sampling_multivariate_normal(p[0],n[0],p[1],n[1],p[2],n[2],next_word,NULL,NULL); value = out; layout = "2"; break;
        case 20: code = rm_sampling_unit_sphere(p[0],n[0],next_word,NULL,NULL); value = out; layout = "0"; break; case 21: code = rm_sampling_unit_ball(p[0],n[0],next_word,NULL,NULL); value = out; layout = "0"; break;
        case 22: code = rm_sampling_gamma(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break; case 23: code = rm_sampling_beta(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        case 24: code = rm_sampling_chi_squared(d[0],next_word,NULL,&out,NULL); value = out; layout = "v"; break; case 25: code = rm_sampling_student_t(d[0],next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        case 26: code = rm_sampling_dirichlet(p[0],n[0],p[1],n[1],next_word,NULL,NULL); value = out; layout = "1"; break; case 27: code = rm_sampling_fisher_f(d[0],d[1],&out,next_word,NULL,NULL); value = out; layout = "v"; break;
        case 28: code = rm_sampling_poisson(d[0],&ui,next_word,NULL,NULL); value = (double)ui; layout = "v"; break; case 29: code = rm_sampling_binomial(u[0],d[1],&ui,next_word,NULL,NULL); value = (double)ui; layout = "v"; break;
        case 30: code = rm_sampling_bernoulli(d[0],next_word,NULL,&bi,NULL); value = (double)bi; layout = "v"; break; case 31: code = rm_sampling_bernoulli_ratio(u[0],u[1],next_word,NULL,&bi,NULL); value = (double)bi; layout = "v"; break;
        case 32: code = rm_sampling_geometric(d[0],next_word,NULL,&ui,NULL); value = (double)ui; layout = "v"; break; case 33: code = rm_sampling_hypergeometric(u[0],u[1],u[2],&ui,next_word,NULL,NULL); value = (double)ui; layout = "v"; break;
        case 34: code = rm_sampling_multinomial(u[0],p[1],n[1],p[2],n[2],next_word,NULL,NULL); value = out; layout = "2"; break; case 35: code = rm_sampling_stratified(p[0],n[0],next_word,NULL,NULL); value = out; layout = "0"; break;
        case 36: code = rm_sampling_latin_hypercube(u[0],p[1],n[1],p[2],n[2],next_word,NULL,NULL); value = out; layout = "1"; break; case 44: case 37: code = rm_sampling_latin_hypercube_centered(u[0],p[1],n[1],p[2],n[2],next_word,NULL,NULL); value = out; layout = "1"; break;
        case 38: code = rm_sampling_jittered_grid((uint32_t)u[0],u[1],p[2],n[2],next_word,NULL,NULL); value = out; layout = "2"; break; case 39: code = rm_sampling_choose_sorted(u[0],p[1],n[1],next_word,NULL,NULL); value = out; layout = "1"; break;
        case 40: code = rm_sampling_reservoir_offer(p[0],n[0],&u[1],u[2],next_word,NULL,NULL); value = out; layout = "01"; break; case 41: code = rm_sampling_reservoir_skip_start(u[0],&out,next_word,NULL,NULL); value = out; layout = "v"; break;
        case 42: d[1] = 0.5; u[1] = 0; a[1].number = 0.5; code = rm_sampling_reservoir_skip_next(u[0],&d[1],&ui,&slot,next_word,NULL,NULL); value = (double)ui; layout = "w1vt"; break; case 43: d[2] = 0; u[2] = 0; a[2].number = 0; code = rm_sampling_weighted_reservoir_offer(p[0],n[0],p[1],n[1],&u[2],u[3],d[4],next_word,NULL,NULL); value = out; layout = "012"; break;
        case 45: code = rm_sampling_von_mises(d[0],d[1],next_word,NULL,&out,NULL); value = out; layout = "v"; break;
        default: ++failures; break;
        }
        char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s", (procedures[fn] + 4)); FARPROC proc = GetProcAddress(dll, symbol);
        if (proc == NULL) { (void)fprintf(stderr, "missing rm_sampling_%s\n", (procedures[fn] + 4)); ++failures; continue; }
        if (code != 0) { (void)fprintf(stderr, "valid C case failed: %s\n", (procedures[fn] + 4)); ++failures; continue; }
        compare_valid(replay_call(fn, proc, a), layout, shape, d, u, fd, fi, fj, value, slot);
    }
}
static int check_scope(HMODULE dll) { static const char *const required[] = {"uniform_open","uniform_fine","uniform_below","alias_build","alias_sample","alias_weights_from_float","alias_build_float","exponential","weibull","gumbel","logistic","cauchy","pareto","standard_normal","normal","normal_tail","normal_truncated","normal_between","cholesky_lower","multivariate_normal","unit_sphere","unit_ball","gamma","beta","chi_squared","student_t","dirichlet","fisher_f","poisson","binomial","bernoulli","bernoulli_ratio","geometric","hypergeometric","multinomial","stratified","latin_hypercube","latin_hypercube_centred","latin_hypercube_centered","jittered_grid","choose_sorted","reservoir_offer","reservoir_skip_start","reservoir_skip_next","weighted_reservoir_offer","von_mises"};
    int missing = 0;
    for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
        size_t row = 0; while (row < sizeof procedures / sizeof procedures[0] && strcmp(required[i], (procedures[row] + 4)) != 0) { ++row; }
        char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s", required[i]);
        if (row == sizeof procedures / sizeof procedures[0] || GetProcAddress(dll, symbol) == NULL) { (void)fprintf(stderr, "missing rm_sampling_%s UDF row/export\n", required[i]); ++missing; }
    } return missing;
}
/* Given the von Mises UDF, when its inputs are bad or its words are used up, then Excel gets an error value. */
typedef XLOPER12 * (WINAPI *angle)(double, double, XLOPER12 *);
static void test_von_mises(HMODULE dll) {
    angle von_mises; load((void *)&von_mises, sizeof von_mises, dll, "xll_von_mises");
    uint64_t word = UINT64_C(1) << 52;
    XLOPER12 cells[4096]; for (size_t i = 0; i < 4096; ++i) { cells[i] = (XLOPER12){.xltype = xltypeNum}; memcpy(&cells[i].val.num, &word, sizeof word); }
    XLOPER12 rng = {.val.array = {cells, 1, 4096}, .xltype = xltypeMulti};
    XLOPER12 none = {.val.array = {cells, 0, 0}, .xltype = xltypeMulti};
    check_error(von_mises(0, -1, &rng), xlerrNum);
    check_error(von_mises(0, 1e16, &rng), xlerrNum);
    check_error(von_mises(1, 1, &none), xlerrValue);
    const XLOPER12 *good = von_mises(0, 1, &rng);
    if (good == NULL || good->xltype != xltypeNum || !(good->val.num > -3.1415926535898 && good->val.num <= 3.1415926535898)) { ++failures; }
}
#include "docs_part.h"
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 2; }
    WCHAR absolute[32768];
    DWORD length = GetFullPathNameW(path, 32768, absolute, NULL);
    if (length == 0 || length >= 32768) { return 2; }
    HMODULE dll = LoadLibraryW(absolute);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 2; }
    if (check_scope(dll) != 0) { (void)FreeLibrary(dll); return 1; }
    test_udfs(dll);
    test_new_udfs(dll);
    test_von_mises(dll);
    failures += test_docs(dll);
    failures += replay(dll, argc > 2 ? argv[2] : NULL);
    if (FreeLibrary(dll) == 0) { ++failures; }
    (void)printf("XLL: 45 registrations and UDF valid/invalid checks: %d failures\n", failures);
    return failures == 0 ? 0 : 1;
}
