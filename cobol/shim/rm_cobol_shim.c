/* Helpers for the COBOL tests. A COBOL program returns a 32-bit int, so it cannot be a next_u64
 * callback. This file gives the C library a callback that reads words from a table of COBOL.
 * The table is: word 0 = count of words, word 1 = next position, words 2.. = the words.
 * When the words are used up the callback returns 0. */
#include <stddef.h>
#include <stdint.h>

#include "ricemath_sampling.h"

static uint64_t rm_cobol_next_word(void *ctx)
{
    uint64_t *table = (uint64_t *)ctx;
    uint64_t pos;
    if (table == NULL) {
        return 0;
    }
    pos = table[1];
    if (pos >= table[0]) {
        return 0;
    }
    table[1] = pos + 1u;
    return table[2u + pos];
}

/* The address of the callback, to pass BY VALUE as next_u64. */
rm_sampling_next_u64 rm_cobol_next_word_address(void);
rm_sampling_next_u64 rm_cobol_next_word_address(void)
{
    return rm_cobol_next_word;
}

/* Exact C conversions between the two float widths (a COBOL MOVE may round differently). */
void rm_cobol_widen(const float *from, double *to);
void rm_cobol_widen(const float *from, double *to)
{
    *to = (double)*from;
}

void rm_cobol_narrow(const double *from, float *to);
void rm_cobol_narrow(const double *from, float *to)
{
    *to = (float)*from;
}
