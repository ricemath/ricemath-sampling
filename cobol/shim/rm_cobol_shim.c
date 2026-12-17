/* Helpers for the COBOL tests: a next_u64 callback that reads words from a COBOL table
 * (word 0 = count, word 1 = next position, words 2.. = the words; 0 when used up),
 * exact float/double conversions, and a hex reader. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_sampling.h"

static uint64_t rm_cobol_next_word(void *ctx)
{
    uint64_t *t = (uint64_t *)ctx;
    return (t == NULL || t[1] >= t[0]) ? 0 : t[2u + t[1]++];
}

rm_sampling_next_u64 rm_cobol_next_word_address(void);
rm_sampling_next_u64 rm_cobol_next_word_address(void) { return rm_cobol_next_word; }

void rm_cobol_widen(const float *from, double *to);
void rm_cobol_widen(const float *from, double *to) { *to = (double)*from; }

void rm_cobol_narrow(const double *from, float *to);
void rm_cobol_narrow(const double *from, float *to) { *to = (float)*from; }

/* 16 hex digits (high digit first) to the 8 bytes of that value in memory order. */
void rm_cobol_hex(const char *hex, uint64_t *to);
void rm_cobol_hex(const char *hex, uint64_t *to)
{
    char buf[17];
    memcpy(buf, hex, 16);
    buf[16] = '\0';
    *to = strtoull(buf, NULL, 16);
}
