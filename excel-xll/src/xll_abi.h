/* Own interoperability declarations; 64-bit Windows only. No SDK header used.
 * Public Excel C API reference facts, recalled without reading source text.
 * A single reference has a two-byte count, padding and four 32-bit bounds: 20
 * bytes. Eight-byte union alignment rounds this to 24. xltype follows at byte
 * 24; alignment rounds the complete 28-byte payload up to 32 bytes. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h> // IWYU pragma: export
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(XLOPER12) == 32, "64-bit XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 discriminator offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64, xltypeInt = 2048,
       xlbitXLFree = 0x1000, xlbitDLLFree = 0x4000, xlerrValue = 15, xlerrNum = 36,
       xlretSuccess = 0, xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *xll_callback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
