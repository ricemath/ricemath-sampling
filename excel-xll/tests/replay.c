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
        /* Given centered fixture records, when the deprecated export runs, then bits agree too. */
        if (strcmp(fields[2], "latin_hypercube_centered") == 0) {
            fields[2] = "latin_hypercube_centred";
            differences += replay_record(fields, dll, &replayed, &skipped, &other, differences);
        }
    }
    if (rows != end || ferror(file)) { ++differences; } (void)fclose(file);
    (void)printf("XLL replay: %llu replayed, %llu integers above 2^53 skipped, %llu other precision/unregistered, %d differences\n", (unsigned long long)replayed, (unsigned long long)skipped, (unsigned long long)other, differences); return differences;
}
