/* C99 ABI and sampler checks, using an independent caller-owned random source. */
#include "ricemath_sampling.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct source { uint64_t state, calls; };
static unsigned checks = 0;
static int failed = 0;
static void check(int pass, const char *name)
{
    ++checks;
    if (!pass) { printf("FAILED: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
static uint64_t splitmix64(void *ctx)
{
    struct source *s = ctx;
    uint64_t z;
    ++s->calls;
    s->state += UINT64_C(0x9E3779B97F4A7C15);
    z = s->state;
    z = (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB);
    return z ^ (z >> 31);
}
#define SAMPLE(fn, ...) (CHECK(fn(__VA_ARGS__, splitmix64, &s, &x, NULL) == 0), CHECK(isfinite(x)))
#define CASES(T, S) static void samples##S(void) { \
    struct source s = {1, 0}; \
    T x = (T)0; T points[12] = {0}; T keys[2] = {0}; \
    uint64_t items[2] = {0}; uint64_t g = 0; uint32_t perm[4] = {0}; \
    size_t len = 0; int32_t b = -1; \
    CHECK(rm_sampling_standard_normal##S(splitmix64, &s, &x, NULL) == 0 && isfinite(x)); \
    CHECK(rm_sampling_uniform_fine##S(splitmix64, &s, &x, NULL) == 0 && isfinite(x)); \
    SAMPLE(rm_sampling_normal##S, (T)0, (T)1); \
    SAMPLE(rm_sampling_normal_tail##S, (T)2); \
    SAMPLE(rm_sampling_normal_truncated##S, (T)-1, (T)1); \
    SAMPLE(rm_sampling_normal_between##S, (T)0, (T)1, (T)-1, (T)1); \
    CHECK(rm_sampling_cholesky_lower##S(points, 1, 1, keys, 1, NULL) != 0); \
    CHECK(rm_sampling_multivariate_normal##S(points, 1, points + 1, 1, keys, 1, splitmix64, &s, NULL) != 0); \
    CHECK(rm_sampling_unit_sphere##S(points, 2, splitmix64, &s, NULL) == 0); \
    CHECK(rm_sampling_unit_ball##S(points, 2, splitmix64, &s, NULL) == 0); \
    { uint64_t scaled[2] = {0}; uint64_t threshold[2] = {0}; uint32_t alias[2] = {0}; uint32_t work[2] = {0}; uint32_t lost = 0; \
      const T weights[2] = {(T)1, (T)2}; \
      CHECK(rm_sampling_alias_weights_from_float##S(weights, 2, scaled, 2, &lost, NULL) == 0); \
      CHECK(rm_sampling_alias_build_float##S(weights, 2, scaled, 2, threshold, 2, alias, 2, work, 2, &g, NULL) == 0); } \
    SAMPLE(rm_sampling_exponential##S, (T)1); \
    SAMPLE(rm_sampling_weibull##S, (T)1.5, (T)2); \
    SAMPLE(rm_sampling_gumbel##S, (T)0, (T)1); \
    SAMPLE(rm_sampling_logistic##S, (T)0, (T)1); \
    SAMPLE(rm_sampling_cauchy##S, (T)0, (T)1); \
    SAMPLE(rm_sampling_von_mises##S, (T)0.5, (T)2); \
    SAMPLE(rm_sampling_pareto##S, (T)2, (T)1); \
    SAMPLE(rm_sampling_gamma##S, (T)0.4, (T)1); \
    SAMPLE(rm_sampling_gamma##S, (T)3.5, (T)2); \
    SAMPLE(rm_sampling_beta##S, (T)2, (T)5); \
    SAMPLE(rm_sampling_chi_squared##S, (T)3); \
    SAMPLE(rm_sampling_student_t##S, (T)3); \
    CHECK(rm_sampling_fisher_f##S((T)2, (T)5, &x, splitmix64, &s, NULL) == 0 && isfinite(x)); \
    { const T alpha[2] = {(T)1, (T)2}; \
      CHECK(rm_sampling_dirichlet##S(alpha, 2, points, 2, splitmix64, &s, NULL) == 0); \
      CHECK(rm_sampling_multinomial##S(8, alpha, 2, items, 2, splitmix64, &s, NULL) == 0 && items[0] + items[1] == 8); } \
    CHECK(rm_sampling_poisson##S((T)2, &g, splitmix64, &s, NULL) == 0); \
    CHECK(rm_sampling_binomial##S(8, (T)0.5, &g, splitmix64, &s, NULL) == 0 && g <= 8); \
    { T old_pts[12]; struct source s2 = s; struct source s3 = s; \
      CHECK(rm_sampling_latin_hypercube_centered##S(4, old_pts, 12, perm, 4, splitmix64, &s2, NULL) == 0); \
      _Pragma("GCC diagnostic push") _Pragma("GCC diagnostic ignored \"-Wdeprecated-declarations\"") \
      CHECK(rm_sampling_latin_hypercube_centred##S(4, points, 12, perm, 4, splitmix64, &s3, NULL) == 0); \
      _Pragma("GCC diagnostic pop") \
      for (size_t q = 0; q < 12; ++q) { CHECK(old_pts[q] == points[q]); } } \
    CHECK(rm_sampling_jittered_grid##S(2, 2, points, 8, splitmix64, &s, NULL) == 0); \
    CHECK(rm_sampling_reservoir_skip_start##S(4, &x, splitmix64, &s, NULL) == 0 && x > (T)0 && x < (T)1); \
    CHECK(rm_sampling_reservoir_skip_next##S(4, &x, &g, &items[0], splitmix64, &s, NULL) == 0 && items[0] < 4); \
    CHECK(rm_sampling_bernoulli##S((T)0.3, splitmix64, &s, &b, NULL) == 0 && (b == 0 || b == 1)); \
    CHECK(rm_sampling_geometric##S((T)0.25, splitmix64, &s, &g, NULL) == 0); \
    CHECK(rm_sampling_weighted_reservoir_offer##S(items, 2, keys, 2, &len, 1, (T)1, splitmix64, &s, NULL) == 0 && len == 1 && items[0] == 1 && isfinite(keys[0])); \
    CHECK(rm_sampling_stratified##S(points, 8, splitmix64, &s, NULL) == 0); \
    for (size_t i = 0; i < 8; ++i) { \
        CHECK(points[i] >= (T)i / (T)8 && points[i] <= (T)(i + 1) / (T)8); \
    } \
    CHECK(rm_sampling_latin_hypercube##S(4, points, 12, perm, 4, splitmix64, &s, NULL) == 0); \
    for (size_t i = 0; i < 12; ++i) { CHECK(isfinite(points[i])); } \
}
CASES(double, )
CASES(float, _f32)
/* Given the existing oracle rows, both C spellings preserve every expected bit. */
#define LHS_FIXTURES(T, S, PATH) static void lhs_fixtures##S(void) { \
    FILE *file = fopen(PATH, "r"); \
    char line[512]; unsigned rows = 0; \
    CHECK(file != NULL); if (file == NULL) { return; } \
    while (fgets(line, sizeof(line), file) != NULL) { \
        char function[64]; char variant[64]; char error[16]; char args[64]; char value[64]; \
        char *end = NULL; const char *seed_text = NULL; const char *index_text = NULL; \
        size_t n; size_t d; size_t index; uint64_t seed; \
        if (sscanf(line, "%63s %63s %63s %15s %63s", function, variant, args, error, value) != 5 || \
            strcmp(function, "latin_hypercube_centered") != 0 || strcmp(error, "-") != 0) { continue; } \
        n = (size_t)strtoul(args, &end, 10); \
        CHECK(*end == ','); if (*end != ',') { continue; } \
        d = (size_t)strtoul(end + 1, NULL, 10); \
        seed_text = strstr(variant, "/s"); index_text = strstr(variant, "/i"); \
        CHECK(seed_text != NULL && index_text != NULL); \
        if (seed_text == NULL || index_text == NULL) { continue; } \
        seed = (uint64_t)strtoull(seed_text + 2, NULL, 10); index = (size_t)strtoul(index_text + 2, NULL, 10); \
        CHECK(n <= 1000 && n * d <= 2000 && index < n * d); \
        if (n == 0 || n > 1000 || d == 0 || d > 3 || n * d > 2000 || index >= 2000 || index >= n * d) { continue; } \
        { T canonical[2000] = {0}; T legacy[2000] = {0}; uint32_t perm[1000] = {0}; \
          struct source first = {seed, 0}; struct source second = {seed, 0}; T expected = (T)strtod(value, NULL); \
          uint64_t expected_bits = 0; uint64_t canonical_bits = 0; uint64_t legacy_bits = 0; \
          CHECK(rm_sampling_latin_hypercube_centered##S(n, canonical, n * d, perm, n, splitmix64, &first, NULL) == 0); \
          _Pragma("GCC diagnostic push") _Pragma("GCC diagnostic ignored \"-Wdeprecated-declarations\"") \
          CHECK(rm_sampling_latin_hypercube_centred##S(n, legacy, n * d, perm, n, splitmix64, &second, NULL) == 0); \
          _Pragma("GCC diagnostic pop") \
          memcpy(&canonical_bits, &canonical[index], sizeof(T)); \
          memcpy(&legacy_bits, &legacy[index], sizeof(T)); memcpy(&expected_bits, &expected, sizeof(T)); \
          CHECK(canonical_bits == expected_bits); CHECK(legacy_bits == expected_bits); \
          CHECK(first.calls == second.calls); ++rows; } \
    } \
    CHECK(rows == 40); CHECK(fclose(file) == 0); \
}
LHS_FIXTURES(double, , "tests/data/stratified_grid.tsv")
LHS_FIXTURES(float, _f32, "tests/data/stratified_grid_f32.tsv")
static void error_details(void)
{
    struct source s = {42, 0};
    double out = 0.0;
    rm_sampling_error_detail detail;
    CHECK(sizeof(detail) == 208);
    CHECK(offsetof(rm_sampling_error_detail, code) == 0);
    CHECK(offsetof(rm_sampling_error_detail, set) == 4);
    CHECK(offsetof(rm_sampling_error_detail, expected) == 8);
    CHECK(offsetof(rm_sampling_error_detail, found) == 16);
    CHECK(offsetof(rm_sampling_error_detail, index) == 24);
    CHECK(offsetof(rm_sampling_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_sampling_error_detail, found_value) == 40);
    CHECK(offsetof(rm_sampling_error_detail, field) == 48);
    CHECK(offsetof(rm_sampling_error_detail, reason) == 80);
    CHECK(rm_sampling_normal(NAN, 1.0, splitmix64, &s, &out, &detail) == 257);
    CHECK(detail.code == 257 && detail.set == 0);
    CHECK(strcmp(detail.field, "mean") == 0);
    CHECK(strcmp(detail.reason, "must be finite") == 0);
    CHECK(rm_sampling_normal(0.0, 1.0, splitmix64, &s, NULL, &detail) == 1284);
    CHECK(detail.code == 1284 && strcmp(detail.field, "out") == 0);
    CHECK(rm_sampling_normal(0.0, 1.0, splitmix64, &s, &out, &detail) == 0);
    const unsigned char *bytes = (const unsigned char *)&detail;
    for (size_t i = 0; i < sizeof(detail); ++i) { CHECK(bytes[i] == 0); }
}
int main(void)
{
    lhs_fixtures(); lhs_fixtures_f32();
    struct source s = {0, 0};
    double result = -99.0; float xf = 0.0f;
    uint64_t n = 99; uint64_t chosen[5] = {0}; uint64_t shuffled[10]; uint64_t seen = 0;
    int32_t trial = -1;
    { struct source h = {0, 0};
      CHECK(rm_sampling_hypergeometric(10, 4, 3, &n, splitmix64, &h, NULL) == 0 && n <= 3); }
    CHECK(splitmix64(&s) == UINT64_C(16294208416658607535));
    CHECK(rm_sampling_uniform_open(0, &result, NULL) == 0 &&
          result >= ldexp(1.0, -53) && result <= ldexp(1.0, -53));
    CHECK(rm_sampling_uniform_open_f32(UINT64_MAX, &xf, NULL) == 0 &&
          xf >= 1.0f - 0x1p-24f && xf <= 1.0f - 0x1p-24f);
    CHECK(rm_sampling_uniform_below(1, splitmix64, &s, &n, NULL) == 0 && n == 0);
    CHECK(rm_sampling_bernoulli_ratio(0, 1, splitmix64, &s, &trial, NULL) == 0 && trial == 0);
    CHECK(rm_sampling_bernoulli_ratio(1, 1, splitmix64, &s, &trial, NULL) == 0 && trial == 1);
    CHECK(rm_sampling_choose_sorted(5, chosen, 5, splitmix64, &s, NULL) == 0);
    for (size_t i = 0; i < 5; ++i) { CHECK(chosen[i] == (uint64_t)i); }
    for (size_t i = 0; i < 10; ++i) { shuffled[i] = (uint64_t)i; }
    CHECK(rm_sampling_shuffle_u64(shuffled, 10, splitmix64, &s, NULL) == 0);
    for (uint64_t i = 0; i < 10; ++i) {
        unsigned count = 0;
        for (size_t j = 0; j < 10; ++j) { if (shuffled[j] == i) { ++count; } }
        CHECK(count == 1);
    }
    CHECK(rm_sampling_reservoir_offer(shuffled, 4, &seen, 7, splitmix64, &s, NULL) == 0 && seen == 1);
    const uint64_t weights[4] = {1, 2, 3, 4}; uint64_t threshold[4] = {0}; uint64_t total = 0;
    uint32_t alias[4] = {0}; uint32_t work[4] = {0};
    size_t index = 99;
    CHECK(rm_sampling_alias_build(weights, 4, threshold, 4, alias, 4, work, 3, &total, NULL) == 1793);
    CHECK(rm_sampling_alias_build((const uint64_t[]){7}, 1, threshold, 1, alias, 1, work, 1, &total, NULL) == 0 &&
          total == 7 && threshold[0] == 7 && alias[0] == 0);
    CHECK(rm_sampling_alias_sample(threshold, 1, alias, 1, total, splitmix64, &s, &index, NULL) == 0 && index == 0);
    /* A total wider than 32 bits detects a narrowed header argument. */
    total = UINT64_C(1) << 40; threshold[0] = total;
    CHECK(rm_sampling_alias_sample(threshold, 1, alias, 1, total, splitmix64, &s, &index, NULL) == 0 && index == 0);
    error_details();
    samples(); samples_f32();
    s.state = 1; s.calls = 0; result = -99.0;
    CHECK(rm_sampling_normal(NAN, 1.0, splitmix64, &s, &result, NULL) == 257);
    CHECK(result >= -99.0 && result <= -99.0 && s.calls == 0);
    CHECK(rm_sampling_error_kind(257) == 1);
    CHECK(strcmp(rm_sampling_error_kind_name(257), "invalid_input") == 0);
    CHECK(rm_sampling_normal(0.0, 1.0, NULL, &s, &result, NULL) == 772);
    CHECK(rm_sampling_normal(0.0, 1.0, splitmix64, &s, NULL, NULL) == 1284);
    CHECK(s.calls == 0);
    s.state = 13;
    CHECK(rm_sampling_pareto(0.002, 1.0, splitmix64, &s, &result, NULL) == 2);
    const char *names[] = {"ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"};
    for (int32_t i = 0; i <= 6; ++i) { CHECK(strcmp(rm_sampling_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_sampling_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_sampling_version()) > 0);
    CHECK(RM_SAMPLING_BELOW_ROUND_LIMIT == 64u);
    printf("%u checks\n", checks);
    return failed;
}
