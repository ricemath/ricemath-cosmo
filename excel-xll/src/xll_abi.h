#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own Excel C API declarations, for 64-bit Windows only. No SDK header is used. */
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef wchar_t XCHAR;
typedef struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { struct XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
} XLOPER12;
/* The largest ABI union arm occupies 24 bytes; the 4-byte tag follows it.
 * Alignment to an 8-byte boundary rounds the complete object from 28 to 32. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 ABI");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 tag offset");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xlbitXLFree = 0x1000, xltypeMissing = 128, xltypeNil = 256, xltypeInt = 2048,
       xlerrValue = 15, xlerrNum = 36, xlerrNA = 42, xlretSuccess = 0, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9,
       xlfRegister = 149 };
typedef int (WINAPI *Excel12vFn)(int, int, XLOPER12 **, XLOPER12 *);
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *c, double z);
#include "udf_list.h"
#undef UDF
#include "udf_halo.h"
#undef HUDF
#endif
