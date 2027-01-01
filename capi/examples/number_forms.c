/* Number forms use caller-owned conversion work. */
#include "ricemath_sampling.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    float sample = 0;
    uint64_t scaled[2] = {0, 0};
    double values[2] = {0, 0};
    uint32_t lost = 0;
    const int64_t integers[2] = {1, 3};
    const rm_ratio ratios[2] = {{1, 1}, {3, 1}};
    if (rm_sampling_uniform_open_f32(0, &sample, NULL) != 0) { return 1; }
    (void)printf("f32: %.24f\n", (double)sample);
    if (rm_sampling_alias_weights_from_float_i64(integers, 2, scaled, 2, values, 2, &lost, NULL) != 0) { return 1; }
    (void)printf("i64: %" PRIu64 " %" PRIu64 "; discarded=%" PRIu32 "\n", scaled[0], scaled[1], lost);
    if (rm_sampling_alias_weights_from_float_ratio(ratios, 2, scaled, 2, values, 2, &lost, NULL) != 0) { return 1; }
    (void)printf("ratio: %" PRIu64 " %" PRIu64 "; discarded=%" PRIu32 "\n", scaled[0], scaled[1], lost);
    return 0;
}
