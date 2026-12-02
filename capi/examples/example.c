/* C99 example: caller-owned SplitMix64 source, shared by consecutive calls. */
#include "ricemath_sampling.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static uint64_t splitmix64(void *ctx)
{
    uint64_t *state = ctx;
    *state += UINT64_C(0x9E3779B97F4A7C15);
    uint64_t z = *state;
    z = (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB);
    return z ^ (z >> 31);
}
static void require_ok(int32_t code)
{
    if (code != RM_SAMPLING_OK) { exit(EXIT_FAILURE); }
}
int main(void)
{
    uint64_t state = 42;
    uint64_t total = 0;
    uint64_t threshold[4];
    uint64_t chosen[3];
    const uint64_t weights[4] = {1, 2, 3, 4};
    uint32_t alias[4];
    uint32_t work[4];
    double x = 0.0;
    float strata[4];
    size_t index = 0;
    rm_sampling_error_detail detail;
    require_ok(rm_sampling_uniform_open(UINT64_C(1) << 63, &x, NULL));
    printf("uniform_open %.17g\n", x);
    require_ok(rm_sampling_standard_normal(splitmix64, &state, &x, NULL));
    printf("standard_normal %.17g\n", x);
    require_ok(rm_sampling_normal(10.0, 2.0, splitmix64, &state, &x, NULL));
    printf("normal %.17g\n", x);
    require_ok(rm_sampling_gamma(2.0, 1.0, splitmix64, &state, &x, NULL));
    printf("gamma %.17g\n", x);
    require_ok(rm_sampling_alias_build(weights, 4, threshold, 4, alias, 4, work, 4, &total, NULL));
    printf("alias total %" PRIu64, total);
    for (size_t i = 0; i < 5; ++i) {
        require_ok(rm_sampling_alias_sample(threshold, 4, alias, 4, total, splitmix64, &state, &index, NULL));
        printf(" %zu", index);
    }
    printf("\n");
    require_ok(rm_sampling_choose_sorted(10, chosen, 3, splitmix64, &state, NULL));
    printf("choose_sorted %" PRIu64 " %" PRIu64 " %" PRIu64 "\n", chosen[0], chosen[1], chosen[2]);
    require_ok(rm_sampling_stratified_f32(strata, 4, splitmix64, &state, NULL));
    printf("stratified_f32");
    for (size_t i = 0; i < 4; ++i) { printf(" %.9g", (double)strata[i]); }
    printf("\n");
    state = 13;
    int32_t code = rm_sampling_pareto(0.002, 1.0, splitmix64, &state, &x, &detail);
    printf("pareto %" PRId32 " %s %s %s\n", code, rm_sampling_error_kind_name(code),
           rm_sampling_version(), detail.reason);
    return 0;
}
