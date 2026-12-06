/* Console host: registration and direct C parity without Excel. */
#include <stddef.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <winnls.h>
#include <stringapiset.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stdint.h>
#include "ricemath_interp.h"
#include <stdio.h>
#include <string.h>
static unsigned failures, registrations, frees;
static const char *const ids[] = {"CHECK_GRID", "CHECK_VALUES", "FIND_INTERVAL", "AKIMA_SLOPES", "MAKIMA_SLOPES", "BILINEAR", "PCHIP_SLOPES", "PERIODIC_SPLINE_SLOPES", "CUBIC_SPLINE_SLOPES", "BICUBIC_SLOPES", "BICUBIC"};
static const char *const types[] = {"QC%QB$", "QC%QB$", "QQB$", "QQQ$", "QQQ$", "QQQQQB$", "QQQ$", "QQQ$", "QQQQ$", "QQQQ$", "QQQQQQB$"};
static const char *const procedures[] = {"xll_check_grid", "xll_check_values", "xll_find_interval", "xll_akima_slopes", "xll_makima_slopes", "xll_bilinear", "xll_pchip_slopes", "xll_periodic_spline_slopes", "xll_cubic_spline_slopes", "xll_bicubic_slopes", "xll_bicubic"};
static unsigned seen[11];
static void check(int ok) { if (!ok) { ++failures; (void)fprintf(stderr, "check failed\n"); } }
static int text_is(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s);
    if (v == NULL || v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count < 12) { return 1; }
    ++registrations;
    for (size_t i = 0; i < 11; ++i) {
        char name[64];
        (void)snprintf(name, sizeof(name), "INTERP.%s", ids[i]);
        if (text_is(args[3], name)) {
            ++seen[i]; check(text_is(args[2], types[i])); check(text_is(args[1], procedures[i]));
            check(count == (i < 2 ? 13 : 12));
            check(text_is(args[6], "ricemath interp"));
            check(args[9]->xltype == xltypeStr && args[9]->val.str[0] != 0);
            out->xltype = xltypeNum; out->val.num = (double)registrations; return xlretSuccess;
        }
    }
    check(0); return 1;
}
typedef int (WINAPI *Lifecycle)(void);
typedef XLOPER12 *(WINAPI *Checker)(const XCHAR *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Interval)(XLOPER12 *, double);
/* memcpy preserves the Windows GetProcAddress function pointer representation. */
#define LOAD(target, module, name) do { FARPROC proc = GetProcAddress(module, name); \
    _Static_assert(sizeof(target) == sizeof(proc), "Windows function pointer size"); \
    memcpy((void *)&(target), (const void *)&proc, sizeof(target)); check((target) != NULL); } while (0)
static void result(const XLOPER12 *v, double expected, int error) {
    check(v != NULL);
    if (v == NULL) { return; }
    check(v->xltype == (error ? xltypeErr : xltypeNum));
    if (error) { check(v->val.err == error); }
    else { uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &v->val.num, sizeof(actual_bits));
        memcpy(&expected_bits, &expected, sizeof(expected_bits)); check(actual_bits == expected_bits); }
}
/* The gate builds one host; share its helpers with both test units. */
#define XLL_TEST_UNIT(name) #name // NOLINT(bugprone-suspicious-include): compile the test units in the console host.
#include XLL_TEST_UNIT(replay.c)
#include XLL_TEST_UNIT(docs.c)
#undef XLL_TEST_UNIT
static void new_udfs(HMODULE module) {
    const double x[] = {0, 1, 2, 3, 4}; const double y[] = {0, 1, 4, 2, 0};
    double expected[75]; double work[15]; double args[128];
    rm_interp_end end = {0, 0, 0};
    for (size_t i = 3; i < 11; ++i) {
        if (i == 5 || i >= 9) { continue; }
        size_t k = 0; if (i == 8) { args[k++] = 0; args[k++] = 0; }
        args[k++] = 5; memcpy(args + k, x, sizeof(x)); k += 5; memcpy(args + k, y, sizeof(y)); k += 5;
        int32_t status = 0;
        switch (i) {
        case 3: status = rm_interp_akima_slopes(x, y, 5, expected, NULL); break;
        case 4: status = rm_interp_makima_slopes(x, y, 5, expected, NULL); break;
        case 6: status = rm_interp_pchip_slopes(x, y, 5, expected, NULL); break;
        case 7: status = rm_interp_periodic_spline_slopes(x, y, 5, work, expected, NULL); break;
        case 8: status = rm_interp_cubic_spline_slopes(x, y, 5, end, work, expected, NULL); break;
        default: check(0); break;
        }
        check(status == 0); check(equal_output(invoke(module, procedures[i] + 4, args, k, 0), status, expected, 5));
    }
    double z[25]; double slopes[75];
    for (size_t i = 0; i < 5; ++i) { for (size_t j = 0; j < 5; ++j) { z[5 * i + j] = (double)i + (double)j; } }
    rm_interp_grid2 grid = {x, 5, x, 5, z};
    check(rm_interp_bicubic_slopes(&grid, work, slopes, NULL) == 0);
    args[0] = 5; args[1] = 5; memcpy(args + 2, x, sizeof(x)); memcpy(args + 7, x, sizeof(x)); memcpy(args + 12, z, sizeof(z));
    check(equal_output(invoke(module, "bicubic_slopes", args, 37, 0), 0, slopes, 75));
    memmove(args + 2, args, 37 * sizeof(double)); args[0] = 0.5; args[1] = 1.5;
    check(rm_interp_bilinear(&grid, args[0], args[1], 0, expected, NULL) == 0);
    check(equal_output(invoke(module, "bilinear", args, 39, 0), 0, expected, 3));
    memcpy(args + 39, slopes, sizeof(slopes));
    check(rm_interp_bicubic(&grid, slopes, args[0], args[1], 0, expected, NULL) == 0);
    check(equal_output(invoke(module, "bicubic", args, 114, 0), 0, expected, 3));
    GridCall bilinear_fn = NULL; LOAD(bilinear_fn, module, "xll_bilinear");
    XLOPER12 cells[5]; XLOPER12 a = operand(x, 5, cells);
    if (bilinear_fn != NULL) {
        result(bilinear_fn(&a, &a, &a, &a, 0.5), 0, xlerrNum);
        XLOPER12 zcells[25]; XLOPER12 pcells[2];
        XLOPER12 zv = operand(z, 25, zcells); XLOPER12 pv = operand(args, 2, pcells);
        result(bilinear_fn(&a, &a, &zv, &pv, 0.5), 0, xlerrNum);
    }
    SplineCall spline_fn = NULL; LOAD(spline_fn, module, "xll_cubic_spline_slopes");
    const double bad_end[] = {1.5, 0, 0}; XLOPER12 ecells[3]; XLOPER12 ev = operand(bad_end, 3, ecells);
    if (spline_fn != NULL) { result(spline_fn(&a, &a, &ev), 0, xlerrNum); }
    SlopeCall pchip_fn = NULL; LOAD(pchip_fn, module, "xll_pchip_slopes");
    if (pchip_fn != NULL) { result(pchip_fn(&a, NULL), 0, xlerrNum); }
}
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 1; }
    Lifecycle open = NULL; Lifecycle close = NULL;
    Checker grid = NULL; Checker values = NULL; Interval interval = NULL;
    LOAD(open, module, "xlAutoOpen"); LOAD(close, module, "xlAutoClose");
    LOAD(grid, module, "xll_check_grid"); LOAD(values, module, "xll_check_values");
    LOAD(interval, module, "xll_find_interval");
    if (open == NULL || close == NULL || grid == NULL || values == NULL || interval == NULL) { return 1; }
    check(open() == 1); check(registrations == 11);
    for (size_t i = 0; i < 11; ++i) {
        if (seen[i] != 1 || GetProcAddress(module, procedures[i]) == NULL) { (void)fprintf(stderr, "missing UDF row: rm_interp_%s\n", procedures[i] + 4); check(0); }
    }
    docs_check(module);
    new_udfs(module);
    XLOPER12 cells[4] = {0}; XLOPER12 array = {0}; const double x[] = {0, 1, 2, 3};
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = x[i]; }
    array.xltype = xltypeMulti; array.val.array.lparray = cells;
    array.val.array.rows = 2; array.val.array.columns = 2;
    result(grid(L"x", &array, 2), rm_interp_check_grid(x, 4, 2, NULL) == 0 ? 1 : 0, 0);
    result(values(L"v", &array, 4), rm_interp_check_values(x, 4, NULL) == 0 ? 1 : 0, 0);
    size_t index = 0; check(rm_interp_find_interval(x, 4, 1, &index, NULL) == 0);
    result(interval(&array, 1), (double)index, 0);
    result(values(L"v", &array, 3), 0, xlerrNum);
    array.val.array.rows = 0; result(interval(&array, 1), 0, xlerrNum);
    array.val.array.rows = 2;
    result(grid(L"x", &array, -1), 0, xlerrNum);
    result(grid(L"x", &array, 1.5), 0, xlerrNum);
    result(values(L"v", &array, 16777217), 0, xlerrNum);
    cells[1].val.num = -1; result(grid(L"x", &array, 2), 0, xlerrNum);
    array.val.array.lparray[0].xltype = xltypeStr; result(values(L"v", &array, 4), 0, xlerrNum);
    array.val.array.lparray = NULL;
    result(interval(&array, 1), 0, xlerrNum);
    replay(module, argv[2]);
    check(close() == 1); check(frees >= 7); check(FreeLibrary(module) != 0);
    (void)printf("XLL harness: %u registrations, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
