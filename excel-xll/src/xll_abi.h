/* Own interface declarations. Supported ABI: 64-bit Windows only; no SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { struct XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
} XLOPER12;
/* The single-reference alternative needs 2 + 2 padding + 4*4 = 20 bytes.
 * Eight-byte union alignment rounds that to 24; xltype adds 4 and tail padding
 * rounds the complete object to 32. Unused alternatives occupy reserved space. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 ABI");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
enum { xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeBool = 0x0004,
       xltypeRef = 0x0008, xltypeErr = 0x0010, xltypeMulti = 0x0040,
       xltypeMissing = 0x0080, xltypeNil = 0x0100, xltypeInt = 0x0800,
       xlbitXLFree = 0x1000, xlbitDLLFree = 0x4000 };
enum { xlerrValue = 15, xlerrNA = 42, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
#endif
