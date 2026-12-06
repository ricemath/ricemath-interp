/* Own interface declarations; 64-bit Windows only. No SDK header is used.
 * Reference: Excel C API public interface (read: none; locator: missing).
 * The largest union arm occupies 24 bytes at alignment 8; xltype is a
 * 4-byte DWORD at offset 24, then 4 bytes tail padding: sizeof = 32.
 */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h> // IWYU pragma: export
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error The XLL requires 64-bit Windows
#endif
typedef WCHAR XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(XCHAR) == 2, "Excel UTF-16 character");
_Static_assert(sizeof(XLOPER12) == 32, "Excel 64-bit operand size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
