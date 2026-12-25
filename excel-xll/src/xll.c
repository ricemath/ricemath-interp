/* Excel entry points over the C library; each result belongs to its thread. */
#include <stddef.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include "ricemath_interp.h"
#include <stdlib.h>
#include <string.h>
static ExcelCallback excel;
static _Thread_local XLOPER12 output;
static int call_excel(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return excel == NULL ? -1 : excel(fn, count, args, out);
}
static XLOPER12 *result(int32_t status, double number) {
    int32_t kind = rm_interp_error_kind(status);
    output.xltype = status == 0 ? xltypeNum : xltypeErr;
    if (status == 0) { output.val.num = number; }
    else { output.val.err = kind >= 1 && kind <= 8 ? xlerrNum : xlerrValue; }
    return &output;
}
static int count_value(double value, size_t *out) {
    if (!(value >= 0 && value <= 16777216)) { return 0; }
    *out = (size_t)value; return (double)*out == value;
}
static int32_t numbers(XLOPER12 *input, double **data, size_t *n) {
    XLOPER12 coerced = {0}; XLOPER12 type = {0};
    type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || call_excel(xlCoerce, &coerced, 2, args) != xlretSuccess) { return RM_INTERP_INVALID_INPUT; }
    int32_t status = RM_INTERP_INVALID_INPUT;
    if ((coerced.xltype & ~(uint32_t)(xlbitXLFree | xlbitDLLFree)) == xltypeMulti &&
        coerced.val.array.rows > 0 && coerced.val.array.rows <= 1048576 &&
        coerced.val.array.columns > 0 && coerced.val.array.columns <= 16384 && coerced.val.array.lparray != NULL) {
        *n = (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns;
        *data = malloc(*n * sizeof(**data));
        status = *data == NULL ? RM_INTERP_UNKNOWN_ERROR : RM_INTERP_OK;
        for (size_t i = 0; status == 0 && i < *n; ++i) {
            if (coerced.val.array.lparray[i].xltype != xltypeNum) { status = RM_INTERP_INVALID_INPUT; }
            else { (*data)[i] = coerced.val.array.lparray[i].val.num; }
        }
    }
    XLOPER12 *release[] = {&coerced}; (void)call_excel(xlFree, NULL, 1, release);
    return status;
}
enum Operation { check_grid, check_values, find_interval, akima_slopes, makima_slopes,
    bilinear, pchip_slopes, periodic_spline_slopes, cubic_spline_slopes, bicubic_slopes, bicubic,
    linear_values_sorted, cubic_values_sorted, floater_hormann_weights, barycentric_rational_eval,
    barycentric_rational_derivative, floater_hormann };
static XLOPER12 *evaluate(enum Operation operation, XLOPER12 *input, double arg) {
    double *data = NULL; double number = 1; size_t n = 0; size_t count = 0; size_t index = 0;
    int32_t status = numbers(input, &data, &n);
    if (status == 0 && operation != find_interval && !count_value(arg, &count)) { status = RM_INTERP_INVALID_INPUT; }
    if (status == 0) {
        switch (operation) {
        case check_grid: status = rm_interp_check_grid(data, n, count, NULL); break;
        case check_values: status = n == count ? rm_interp_check_values(data, n, NULL) : RM_INTERP_LENGTH_MISMATCH; break;
        case find_interval: status = rm_interp_find_interval(data, n, arg, &index, NULL); number = (double)index; break;
        default: status = RM_INTERP_INVALID_INPUT; break;
        }
    }
    free(data); return result(status, number);
}
static _Thread_local XLOPER12 result_cells[16384];
static XLOPER12 *vector_result(int32_t status, const double *data, size_t n) {
    if (status != 0) { return result(status, 0); }
    for (size_t i = 0; i < n; ++i) { result_cells[i].xltype = xltypeNum; result_cells[i].val.num = data[i]; }
    output.xltype = xltypeMulti; output.val.array.rows = 1; output.val.array.columns = (int32_t)n;
    output.val.array.lparray = result_cells; return &output;
}
#include "xll_more.h"
static int32_t slope_call(enum Operation op, double **a, size_t n, double *work, double *d) {
    switch (op) {
    case akima_slopes: return rm_interp_akima_slopes(a[0], a[1], n, d, NULL);
    case makima_slopes: return rm_interp_makima_slopes(a[0], a[1], n, d, NULL);
    case pchip_slopes: return rm_interp_pchip_slopes(a[0], a[1], n, d, NULL);
    case periodic_spline_slopes: return rm_interp_periodic_spline_slopes(a[0], a[1], n, work, d, NULL);
    case cubic_spline_slopes: {
        size_t kind = 0; if (!count_value(a[2][0], &kind) || kind > 3) { return RM_INTERP_INVALID_INPUT; }
        rm_interp_end end = {(int32_t)kind, a[2][1], a[2][2]};
        return rm_interp_cubic_spline_slopes(a[0], a[1], n, end, work, d, NULL);
    }
    default: return RM_INTERP_INVALID_INPUT;
    }
}
static int32_t grid_call(enum Operation op, double **a, const size_t *n, double rule, double *work, double *d) {
    rm_interp_grid2 grid = {a[0], n[0], a[1], n[1], a[2]};
    if (op == bicubic_slopes) { return rm_interp_bicubic_slopes(&grid, work, d, NULL); }
    size_t ext = 0; if (!count_value(rule, &ext) || ext > 1) { return RM_INTERP_INVALID_INPUT; }
    if (op == bilinear) { return rm_interp_bilinear(&grid, a[3][0], a[3][1], (int32_t)ext, d, NULL); }
    return rm_interp_bicubic(&grid, a[3], a[4][0], a[4][1], (int32_t)ext, d, NULL);
}
static int is_sorted_batch(enum Operation op) { return op == linear_values_sorted || op == cubic_values_sorted; }
/* The batch operands are x, y, [d,] t; the query vector t is the last one. */
static int32_t sorted_lengths(enum Operation op, const size_t *n, size_t *out) {
    size_t last = op == cubic_values_sorted ? 3 : 2; *out = n[last];
    return n[1] != n[0] || (op == cubic_values_sorted && n[2] != n[0]) ? RM_INTERP_LENGTH_MISMATCH : 0;
}
/* A callback status never crosses the C call: the status is turned into an Excel error by vector_result. */
static int32_t sorted_call(enum Operation op, double **a, const size_t *n, double rule, double *d) {
    size_t ext = 0; if (!count_value(rule, &ext) || ext > 1) { return RM_INTERP_INVALID_INPUT; }
    if (op == linear_values_sorted) {
        rm_interp_curve curve = {a[0], a[1], NULL, n[0], (int32_t)ext};
        return rm_interp_linear_values_sorted(&curve, a[2], n[2], d, NULL);
    }
    rm_interp_curve curve = {a[0], a[1], a[2], n[0], (int32_t)ext};
    return rm_interp_cubic_values_sorted(&curve, a[3], n[3], d, NULL);
}
static int32_t lengths(enum Operation op, const size_t *n, size_t *out, size_t *work) {
    if (is_sorted_batch(op)) { *work = 1; return sorted_lengths(op, n, out); }
    int grid = op == bilinear || op == bicubic || op == bicubic_slopes;
    if (!grid) {
        *out = n[0]; *work = 2 * n[0];
        return n[1] != n[0] || (op == cubic_spline_slopes && n[2] != 3) ? RM_INTERP_LENGTH_MISMATCH : 0;
    }
    size_t nz = n[0] * n[1]; *out = op == bicubic_slopes ? 3 * nz : 3;
    *work = 3 * (n[0] > n[1] ? n[0] : n[1]);
    if (n[2] != nz || (op == bilinear && n[3] != 2) || (op == bicubic && (n[3] != 3 * nz || n[4] != 2))) { return RM_INTERP_LENGTH_MISMATCH; }
    return 0;
}
static XLOPER12 *calculate(enum Operation op, XLOPER12 **inputs, size_t count, double rule) {
    double *a[5] = {NULL}; size_t n[5] = {0}; size_t out = 0; size_t nw = 0; int32_t status = 0;
    for (size_t i = 0; i < count && status == 0; ++i) { status = numbers(inputs[i], &a[i], &n[i]); }
    if (status == 0) { status = lengths(op, n, &out, &nw); }
    if (status == 0 && (out == 0 || out > 16384 || nw > 50331648)) { status = RM_INTERP_INVALID_INPUT; }
    double *d = NULL; double *work = NULL;
    if (status == 0) {
        d = calloc(out, sizeof(*d)); work = calloc(nw, sizeof(*work));
        if (d == NULL || work == NULL) { status = RM_INTERP_UNKNOWN_ERROR; }
    }
    if (status == 0) {
        if (is_sorted_batch(op)) { status = sorted_call(op, a, n, rule, d); }
        else { status = op == bilinear || op == bicubic || op == bicubic_slopes ? grid_call(op, a, n, rule, work, d) : slope_call(op, a, n[0], work, d); }
    }
    XLOPER12 *answer = vector_result(status, d, out);
    free(d); free(work); for (size_t i = 0; i < count; ++i) { free(a[i]); } return answer;
}
/* Floater-Hormann functions: x (and y, w) are ranges; d, t and ext are numbers. A bad count or length gives #NUM!. */
static int32_t rational_check(enum Operation op, const size_t *n, size_t *degree, size_t *ext, double d, double rule) {
    int weights = op == floater_hormann_weights;
    if (!count_value(d, degree) || (!weights && (!count_value(rule, ext) || *ext > 1))) { return RM_INTERP_INVALID_INPUT; }
    if (!weights && n[1] != n[0]) { return RM_INTERP_LENGTH_MISMATCH; }
    if (op != floater_hormann && !weights && n[2] != n[0]) { return RM_INTERP_LENGTH_MISMATCH; }
    return n[0] > 16384 ? RM_INTERP_INVALID_INPUT : 0;
}
static int32_t rational_call(enum Operation op, double **a, const size_t *n, size_t degree, size_t ext, double t, double *w, double *number) {
    switch (op) {
    case floater_hormann_weights: return rm_interp_floater_hormann_weights(a[0], n[0], degree, w, NULL);
    case barycentric_rational_eval: return rm_interp_barycentric_rational_eval(a[0], a[1], a[2], n[0], t, (int32_t)ext, number, NULL);
    case barycentric_rational_derivative: return rm_interp_barycentric_rational_derivative(a[0], a[1], a[2], n[0], t, (int32_t)ext, number, NULL);
    case floater_hormann: return rm_interp_floater_hormann(a[0], a[1], n[0], degree, w, t, (int32_t)ext, number, NULL);
    default: return RM_INTERP_INVALID_INPUT;
    }
}
static XLOPER12 *rational(enum Operation op, XLOPER12 **inputs, size_t count, double d, double t, double rule) {
    double *a[3] = {NULL}; size_t n[3] = {0}; size_t degree = 0; size_t ext = 0; int32_t status = 0; double number = 0;
    for (size_t i = 0; i < count && status == 0; ++i) { status = numbers(inputs[i], &a[i], &n[i]); }
    if (status == 0) { status = rational_check(op, n, &degree, &ext, d, rule); }
    double *w = NULL;
    if (status == 0 && (op == floater_hormann_weights || op == floater_hormann)) {
        w = calloc(n[0], sizeof(*w)); if (w == NULL) { status = RM_INTERP_UNKNOWN_ERROR; }
    }
    if (status == 0) { status = rational_call(op, a, n, degree, ext, t, w, &number); }
    XLOPER12 *answer = op == floater_hormann_weights ? vector_result(status, w, n[0]) : result(status, number);
    free(w); for (size_t i = 0; i < count; ++i) { free(a[i]); } return answer;
}
#define SLOPE(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y) { XLOPER12 *a[] = {x, y}; return calculate(fn, a, 2, 0); }
#define SPLINE(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *end); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *end) { XLOPER12 *a[] = {x, y, end}; return calculate(fn, a, 3, 0); }
#define GRID_SLOPE(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *z); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *z) { XLOPER12 *a[] = {x, y, z}; return calculate(fn, a, 3, 0); }
#define GRID(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *z, XLOPER12 *p, double ext); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *z, XLOPER12 *p, double ext) { XLOPER12 *a[] = {x, y, z, p}; return calculate(fn, a, 4, ext); }
#define LINEAR_SORTED(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *t, double ext); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *t, double ext) { XLOPER12 *a[] = {x, y, t}; return calculate(fn, a, 3, ext); }
#define CUBIC_SORTED(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *d, XLOPER12 *t, double ext); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *d, XLOPER12 *t, double ext) { XLOPER12 *a[] = {x, y, d, t}; return calculate(fn, a, 4, ext); }
#define BICUBIC(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *z, XLOPER12 *d, XLOPER12 *p, double ext); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *z, XLOPER12 *d, XLOPER12 *p, double ext) { XLOPER12 *a[] = {x, y, z, d, p}; return calculate(fn, a, 5, ext); }
#define CHECK(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(const XCHAR *name, XLOPER12 *input, double arg); \
    XLOPER12 *WINAPI xll_##fn(const XCHAR *name, XLOPER12 *input, double arg) { (void)name; return evaluate(fn, input, arg); }
#define INTERVAL(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *input, double arg); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *input, double arg) { return evaluate(fn, input, arg); }
#define RATIONAL_WEIGHTS(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, double d); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, double d) { XLOPER12 *a[] = {x}; return rational(fn, a, 1, d, 0, 0); }
#define RATIONAL_EVAL(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *w, double t, double ext); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, XLOPER12 *w, double t, double ext) { XLOPER12 *a[] = {x, y, w}; return rational(fn, a, 3, 0, t, ext); }
#define RATIONAL_FH(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, double d, double t, double ext); \
    XLOPER12 *WINAPI xll_##fn(XLOPER12 *x, XLOPER12 *y, double d, double t, double ext) { XLOPER12 *a[] = {x, y}; return rational(fn, a, 2, d, t, ext); }
#define UDF(fn, id, shape, help) shape(fn)
#include "udf_list.h"
#undef UDF
struct Registration { const char *procedure, *types, *name, *args, *help; };
#define TYPES_ANY1 "QQ$"
#define ARGS_ANY1 "a"
#define TYPES_ANY2 "QQQ$"
#define ARGS_ANY2 "a,b"
#define TYPES_ANY3 "QQQQ$"
#define ARGS_ANY3 "a,b,c"
#define TYPES_ANY4 "QQQQQ$"
#define ARGS_ANY4 "a,b,c,d"
#define TYPES_ANY5 "QQQQQQ$"
#define ARGS_ANY5 "a,b,c,d,e"
#define TYPES_ANY6 "QQQQQQQ$"
#define ARGS_ANY6 "a,b,c,d,e,f"
#define TYPES_ANY7 "QQQQQQQQ$"
#define ARGS_ANY7 "a,b,c,d,e,f,g"
#define TYPES_CHECK "QC%QB$"
#define TYPES_INTERVAL "QQB$"
#define TYPES_SLOPE "QQQ$"
#define TYPES_SPLINE "QQQQ$"
#define TYPES_GRID_SLOPE "QQQQ$"
#define TYPES_GRID "QQQQQB$"
#define TYPES_BICUBIC "QQQQQQB$"
#define TYPES_LINEAR_SORTED "QQQQB$"
#define TYPES_CUBIC_SORTED "QQQQQB$"
#define TYPES_RATIONAL_WEIGHTS "QQB$"
#define TYPES_RATIONAL_EVAL "QQQQBB$"
#define TYPES_RATIONAL_FH "QQQBBB$"
#define ARGS_RATIONAL_WEIGHTS "x,d"
#define ARGS_RATIONAL_EVAL "x,y,w,t,extrapolate"
#define ARGS_RATIONAL_FH "x,y,d,t,extrapolate"
#define ARGS_SLOPE "x,y"
#define ARGS_SPLINE "x,y,end"
#define ARGS_GRID_SLOPE "x,y,z"
#define ARGS_GRID "x,y,z,p,extrapolate"
#define ARGS_BICUBIC "x,y,z,slopes,p,extrapolate"
#define ARGS_LINEAR_SORTED "x,y,t,extrapolate"
#define ARGS_CUBIC_SORTED "x,y,d,t,extrapolate"
#define ARGS_CHECK "name,values,count"
#define ARGS_INTERVAL "x,t"
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPES_##shape, "INTERP." #id, ARGS_##shape, help},
static const struct Registration registrations[] = {
#include "udf_list.h"
};
#undef UDF
static int register_one(XLOPER12 *module, const struct Registration *row) {
    const char *strings[] = {row->procedure, row->types, row->name, row->args, "", "ricemath interp", "", "", row->help,
                             "Name (text, no unit), or knots in one unit.", "Values or point in the same unit.", "Count (dimensionless integer)."};
    XLOPER12 operands[12] = {0}; XLOPER12 *args[13]; XLOPER12 answer = {0}; XCHAR text[12][256] = {0};
    args[0] = module;
    for (size_t i = 0; i < 12; ++i) {
        size_t n = strlen(strings[i]); if (n > 255) { return 0; }
        text[i][0] = (XCHAR)n;
        for (size_t j = 0; j < n; ++j) { text[i][j + 1] = (XCHAR)(unsigned char)strings[i][j]; }
        operands[i].xltype = i == 4 ? xltypeNum : xltypeStr;
        if (i == 4) { operands[i].val.num = 1; } else { operands[i].val.str = text[i]; }
        args[i + 1] = &operands[i];
    }
    int ok = call_excel(xlfRegister, &answer, row->types[1] == 'C' ? 13 : 12, args) == xlretSuccess && answer.xltype == xltypeNum;
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(address) == sizeof(excel), "Windows function pointer size");
    memcpy((void *)&excel, (const void *)&address, sizeof(excel)); if (excel == NULL) { return 0; }
    XLOPER12 module = {0}; if (call_excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(registrations) / sizeof(registrations[0]); ++i) { if (!register_one(&module, &registrations[i])) { ok = 0; } }
    XLOPER12 *args[] = {&module}; (void)call_excel(xlFree, NULL, 1, args); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR title[] = {15, 'r','i','c','e','m','a','t','h',' ','i','n','t','e','r','p'};
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return result(RM_INTERP_UNKNOWN_ERROR, 0); }
    output.xltype = xltypeStr; output.val.str = title; return &output;
}
