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

/* Helpers for cobol/tests/arrays.cob: read a list of numbers from the text of a reference row. */
#include <math.h>

/* Parse up to max decimal numbers that a comma, a semicolon or a space separates. Returns the count. */
int64_t rm_cobol_parse_doubles(const char *text, double *out, int64_t max);
int64_t rm_cobol_parse_doubles(const char *text, double *out, int64_t max)
{
    int64_t n = 0;
    const char *p = text;
    while (n < max && *p != '\0' && *p != ' ') {
        char *end = NULL;
        out[n] = strtod(p, &end);
        if (end == p) {
            break;
        }
        n++;
        p = end;
        if (*p == ',' || *p == ';') {
            p++;
        }
    }
    return n;
}

/* The same for whole numbers of 64 bits (unsigned). */
int64_t rm_cobol_parse_u64s(const char *text, uint64_t *out, int64_t max);
int64_t rm_cobol_parse_u64s(const char *text, uint64_t *out, int64_t max)
{
    int64_t n = 0;
    const char *p = text;
    while (n < max && *p != '\0' && *p != ' ') {
        char *end = NULL;
        out[n] = strtoull(p, &end, 10);
        if (end == p) {
            break;
        }
        n++;
        p = end;
        if (*p == ',' || *p == ';') {
            p++;
        }
    }
    return n;
}

/* 1 when |y - o| <= k * 2^-52 * scale (exact bits when scale is 0), else 0. */
int32_t rm_cobol_close(double y, double o, double k, double scale);
int32_t rm_cobol_close(double y, double o, double k, double scale)
{
    if (scale <= 0.0) {
        return memcmp(&y, &o, sizeof y) == 0 ? 1 : 0;
    }
    return fabs(y - o) <= k * ldexp(1.0, -52) * scale ? 1 : 0;
}

/* libcob cannot call a name of more than 31 characters: this short name calls
 * rm_sampling_alias_weights_from_float with the same arguments. */
int32_t rm_cobol_alias_weights_ff(const double *weights, size_t weights_len, uint64_t *scaled, size_t scaled_len,
                                  uint32_t *out, rm_sampling_error_detail *detail);
int32_t rm_cobol_alias_weights_ff(const double *weights, size_t weights_len, uint64_t *scaled, size_t scaled_len,
                                  uint32_t *out, rm_sampling_error_detail *detail)
{
    return rm_sampling_alias_weights_from_float(weights, weights_len, scaled, scaled_len, out, detail);
}

/* Helpers for cobol/tests/sources.cob: the SplitMix64 source of the reference rows (tests/common/rng.rs).
 * The context is one 64-bit state that holds the seed at the start. */
static uint64_t rm_cobol_splitmix(void *ctx)
{
    uint64_t *s = (uint64_t *)ctx;
    uint64_t z;
    *s += 0x9E3779B97F4A7C15ULL;
    z = *s;
    z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
    z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
    return z ^ (z >> 31);
}

rm_sampling_next_u64 rm_cobol_splitmix_address(void);
rm_sampling_next_u64 rm_cobol_splitmix_address(void) { return rm_cobol_splitmix; }
