/* Console host: registration and direct C parity without Excel. */
#include <stddef.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <winnls.h>
#include <stringapiset.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <inttypes.h>
#include <stdint.h>
#include "ricemath_interp.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static unsigned failures, registrations, frees;
#include "xll_shapes.h" /* IWYU pragma: keep */
#define UDF(fn, id, shape, help) #id,
static const char *const ids[] = {
#include "udf_list.h"
};
#undef UDF
#define UDF(fn, id, shape, help) TYPES_##shape,
static const char *const types[] = {
#include "udf_list.h"
};
#undef UDF
#define UDF(fn, id, shape, help) "xll_" #fn,
static const char *const procedures[] = {
#include "udf_list.h"
};
#undef UDF
#define UDF_COUNT (sizeof(ids) / sizeof(ids[0]))
static unsigned seen[UDF_COUNT];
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
    for (size_t i = 0; i < UDF_COUNT; ++i) {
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
/* Fixture trace replay through the loaded Excel entry points. */
typedef XLOPER12 *(WINAPI *SlopeCall)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *SplineCall)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *GridCall)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *BicubicCall)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *GridSlopeCall)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
static XLOPER12 operand(const double *values, size_t n, XLOPER12 *cells) {
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    XLOPER12 v = {0}; v.xltype = xltypeMulti; v.val.array.rows = 1;
    v.val.array.columns = (int32_t)n; v.val.array.lparray = cells; return v;
}
static size_t decode(char *text, double *values, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; char *next = text;
    while (next != NULL && n < capacity) {
        char *comma = strchr(next, ','); if (comma != NULL) { *comma = '\0'; }
        uint64_t bits = 0; char *end = NULL;
        bits = strtoull(next, &end, 16);
        if (strlen(next) != 16 || end == NULL || *end != '\0') { check(0); return 0; }
        memcpy(&values[n++], &bits, sizeof(bits)); next = comma == NULL ? NULL : comma + 1;
    }
    check(next == NULL); return n;
}
static XLOPER12 *invoke_slope(HMODULE module, const char *symbol, XLOPER12 *v, int spline) {
    if (spline) { SplineCall fn = NULL; LOAD(fn, module, symbol); return fn == NULL ? NULL : fn(&v[0], &v[1], &v[2]); }
    SlopeCall fn = NULL; LOAD(fn, module, symbol); return fn == NULL ? NULL : fn(&v[0], &v[1]);
}
static XLOPER12 *invoke_grid(HMODULE module, const char *symbol, XLOPER12 *v, int shape, int rule) {
    if (shape == 0) { GridSlopeCall fn = NULL; LOAD(fn, module, symbol); return fn == NULL ? NULL : fn(&v[0], &v[1], &v[2]); }
    if (shape == 1) { GridCall fn = NULL; LOAD(fn, module, symbol); return fn == NULL ? NULL : fn(&v[0], &v[1], &v[2], &v[3], (double)rule); }
    BicubicCall fn = NULL; LOAD(fn, module, symbol); return fn == NULL ? NULL : fn(&v[0], &v[1], &v[2], &v[4], &v[3], (double)rule);
}
static int take_count(const double *a, size_t count, size_t *offset, size_t *n) {
    if (*offset >= count || !(a[*offset] >= 0 && a[*offset] <= 1024)) { check(0); return 0; }
    *n = (size_t)a[(*offset)++]; return 1;
}
static XLOPER12 *invoke_check(HMODULE module, const char *name, const double *a, size_t count) {
    int grid = strcmp(name, "check_grid") == 0; size_t offset = grid ? 1 : 0;
    if (count < offset) { check(0); return NULL; }
    XLOPER12 cells[8192]; XLOPER12 v = operand(a + offset, count - offset, cells);
    Checker fn = NULL; char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", name); LOAD(fn, module, symbol);
    return fn == NULL ? NULL : fn(L"x", &v, grid ? a[0] : (double)count);
}
static XLOPER12 *invoke_interval(HMODULE module, const double *a, size_t count) {
    Interval fn = NULL; LOAD(fn, module, "xll_find_interval"); if (fn == NULL || count < 1) { return NULL; }
    static _Thread_local XLOPER12 cells[8192]; static _Thread_local XLOPER12 v;
    v = operand(a + 1, count - 1, cells); return fn(&v, a[0]);
}
static XLOPER12 take_operand(const double *a, size_t count, size_t *offset, size_t wanted, XLOPER12 *cells) {
    size_t n = count - *offset; if (n > wanted) { n = wanted; }
    XLOPER12 v = operand(a + *offset, n, cells); *offset += n; return v;
}
typedef XLOPER12 *(WINAPI *LinearBatch)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *CubicBatch)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
/* Trace line of a batch call: n, x (n), y (n), [d (n),] one query point; the rule is the extrapolate code. */
static XLOPER12 *invoke_batch(HMODULE module, const char *name, const double *a, size_t count, int rule) {
    int cubic = strcmp(name, "cubic_values_sorted") == 0; size_t offset = 0; size_t n = 0;
    char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", name);
    if (!take_count(a, count, &offset, &n) || n > 1000 || count != offset + (cubic ? 3 : 2) * n + 1) { check(0); return NULL; }
    static _Thread_local XLOPER12 cells[4003]; XLOPER12 v[4];
    for (size_t i = 0; i < (cubic ? 3u : 2u); ++i) { v[i] = take_operand(a, count, &offset, n, cells + i * n); }
    v[cubic ? 3 : 2] = operand(a + offset, 1, cells + 3 * n);
    if (cubic) { CubicBatch fn = NULL; LOAD(fn, module, symbol); return fn == NULL ? NULL : fn(&v[0], &v[1], &v[2], &v[3], (double)rule); }
    LinearBatch fn = NULL; LOAD(fn, module, symbol); return fn == NULL ? NULL : fn(&v[0], &v[1], &v[2], (double)rule);
}
/* Trace line of a curve call: [a, b,] or [t,] then n, x (n), y (n), [d (n)]; the rule is the extrapolate code of the evaluations. */
static XLOPER12 *invoke_curve(HMODULE module, const char *name, const double *a, size_t count, int rule) {
    int cubic = name[0] == 'c'; int integral = strstr(name, "_integral") != NULL; size_t offset = integral ? 2 : 1; size_t n = 0;
    char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", name);
    if (count < offset || !take_count(a, count, &offset, &n) || n > 1000) { check(0); return NULL; }
    static _Thread_local XLOPER12 cells[3000]; static _Thread_local XLOPER12 sc[3]; static _Thread_local XLOPER12 v[6]; size_t k = 0;
    for (size_t i = 0; i < (cubic ? 3u : 2u); ++i) { v[k++] = take_operand(a, count, &offset, n, cells + i * n); }
    const double rule_value = (double)rule; v[k++] = operand(a, 1, sc);
    if (integral) { v[k++] = operand(a + 1, 1, sc + 1); }
    v[k++] = operand(&rule_value, 1, sc + 2);
    FARPROC proc = GetProcAddress(module, symbol); check(proc != NULL); if (proc == NULL) { return NULL; }
    if (cubic && integral) { typedef XLOPER12 *(WINAPI *F6)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); F6 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(&v[0], &v[1], &v[2], &v[3], &v[4], &v[5]); }
    if (cubic || integral) { typedef XLOPER12 *(WINAPI *F5)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); F5 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(&v[0], &v[1], &v[2], &v[3], &v[4]); }
    typedef XLOPER12 *(WINAPI *F4)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); F4 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(&v[0], &v[1], &v[2], &v[3]);
}
static XLOPER12 *invoke(HMODULE module, const char *name, const double *a, size_t count, int rule) {
    if (strstr(name, "_values_sorted") != NULL) { return invoke_batch(module, name, a, count, rule); }
    if (strcmp(name, "linear_eval") == 0 || strcmp(name, "cubic_eval") == 0 || strcmp(name, "linear_integral") == 0 || strcmp(name, "cubic_integral") == 0) {
        return invoke_curve(module, name, a, count, rule);
    }
    if (strncmp(name, "check_", 6) == 0) { return invoke_check(module, name, a, count); }
    if (strcmp(name, "find_interval") == 0) { return invoke_interval(module, a, count); }
    XLOPER12 cells[8192]; XLOPER12 v[5]; size_t n = 0; size_t ny = 0;
    int spline = strcmp(name, "cubic_spline_slopes") == 0;
    int grid = strcmp(name, "bilinear") == 0 || strcmp(name, "bicubic") == 0;
    int grid_slopes = strcmp(name, "bicubic_slopes") == 0;
    size_t offset = grid || spline ? 2 : 0;
    char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", name);
    if (!take_count(a, count, &offset, &n)) { return NULL; }
    ny = n; if ((grid || grid_slopes) && !take_count(a, count, &offset, &ny)) { return NULL; }
    v[0] = take_operand(a, count, &offset, n, cells);
    v[1] = take_operand(a, count, &offset, ny, cells + n);
    const double end[] = {(double)rule, a[0], count > 1 ? a[1] : 0}; XLOPER12 ec[3];
    v[2] = operand(end, 3, ec);
    if (!grid && !grid_slopes) { return invoke_slope(module, symbol, v, spline); }
    size_t nz = n * ny;
    if (n + ny + 4 * nz > 8192) { check(0); return NULL; }
    v[2] = take_operand(a, count, &offset, nz, cells + n + ny);
    XLOPER12 pc[2]; v[3] = operand(a, 2, pc);
    if (strcmp(name, "bicubic") == 0) { v[4] = operand(a + offset, count - offset, cells + n + ny + nz); }
    int shape = grid ? 1 : 0; if (strcmp(name, "bicubic") == 0) { shape = 2; }
    return invoke_grid(module, symbol, v, shape, rule);
}
static int same_bits(double a, double b) {
    uint64_t ab = 0; uint64_t bb = 0; memcpy(&ab, &a, sizeof(ab)); memcpy(&bb, &b, sizeof(bb)); return ab == bb;
}
static int equal_output(const XLOPER12 *out, int status, const double *expected, size_t n) {
    if (out == NULL) { return 0; }
    if (status != 0) { int kind = rm_interp_error_kind(status); return out->xltype == xltypeErr && out->val.err == (kind >= 1 && kind <= 8 ? xlerrNum : xlerrValue); }
    if (out->xltype == xltypeNum) { return n == 0 ? out->val.num == 1 : n == 1 && same_bits(out->val.num, expected[0]); }
    if (out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != (int32_t)n || out->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &out->val.array.lparray[i];
        if (cell->xltype != xltypeNum || !same_bits(cell->val.num, expected[i])) { return 0; }
    }
    return 1;
}
static int split_record(char *line, char **fields) {
    char *p = line; size_t columns = 0;
    while (columns < 10) { fields[columns++] = p; char *tab = strchr(p, '\t'); if (tab == NULL) { break; } *tab = '\0'; p = tab + 1; }
    return columns == 10 && (strcmp(fields[0], "C") == 0 || strcmp(fields[0], "R") == 0);
}
static void replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "missing results: %s\n", path); check(0); return; }
    char line[262144]; unsigned total = 0; unsigned played = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end = 0; int ended = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (ended) { check(0); break; }
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); ended = 1; continue; }
        char *fields[10]; if (!split_record(line, fields)) { check(0); continue; }
        ++total; if (strcmp(fields[1], "f64") != 0) { continue; }
        char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", fields[4]);
        if (GetProcAddress(module, symbol) == NULL) { ++skipped; continue; }
        double args[8192]; double expected[8192]; size_t na = decode(fields[6], args, 8192); size_t ne = decode(fields[8], expected, 8192);
        const XLOPER12 *out = invoke(module, fields[4], args, na, (int)strtol(fields[5], NULL, 10)); ++played;
        if (equal_output(out, (int)strtol(fields[7], NULL, 10), expected, ne)) { continue; }
        if (++differences <= 10) { (void)fprintf(stderr, "%s %s %s: replay difference\n", fields[2], fields[3], fields[4]); }
    }
    check(ferror(file) == 0); check(fclose(file) == 0); check(ended && total == end && played > 0); check(differences == 0);
    (void)printf("XLL replay: %u lines, %u replayed, %u unregistered f64, %u differences\n", total, played, skipped, differences);
}
/* Documentation contract for the console host. */
static int docs_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t len = strcspn(line, "\r\n");
    if (len < capacity) { line[len] = '\0'; }
    return 1;
}
static void docs_format(char *line, size_t capacity, const char *formula, const XLOPER12 *value) {
    int written = snprintf(line, capacity, "%s | ", formula);
    if (written < 0 || (size_t)written >= capacity || value == NULL) { check(0); return; }
    size_t used = (size_t)written;
    if (value->xltype == xltypeErr) {
        check(value->val.err == xlerrNum);
        (void)snprintf(line + used, capacity - used, "#NUM!"); return;
    }
    if (value->xltype != xltypeMulti || value->val.array.lparray == NULL ||
        value->val.array.rows != 1 || value->val.array.columns != 3) { check(0); return; }
    for (size_t i = 0; i < 3; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        check(cell->xltype == xltypeNum);
        written = snprintf(line + used, capacity - used, "%s%.12g", i == 0 ? "" : ", ", cell->val.num);
        if (written < 0 || (size_t)written >= capacity - used) { check(0); return; }
        used += (size_t)written;
    }
}
static void docs_examples(HMODULE module, char lines[4][512]) {
    const double slope[] = {3, 0, 1, 2, 0, 1, 4};
    const double grid[] = {0.25, 0.5, 2, 2, 0, 1, 0, 1, 0, 2, 1, 3};
    const double bad[] = {3, 0, 0, 2, 0, 1, 4};
    docs_format(lines[0], 512, "=INTERP.AKIMA_SLOPES({0,1,2},{0,1,4})",
                invoke(module, "akima_slopes", slope, 7, 0));
    docs_format(lines[1], 512, "=INTERP.PCHIP_SLOPES({0,1,2},{0,1,4})",
                invoke(module, "pchip_slopes", slope, 7, 0));
    docs_format(lines[2], 512, "=INTERP.BILINEAR({0,1},{0,1},{0,2;1,3},{0.25,0.5},0)",
                invoke(module, "bilinear", grid, 12, 0));
    docs_format(lines[3], 512, "=INTERP.PCHIP_SLOPES({0,0,2},{0,1,4})",
                invoke(module, "pchip_slopes", bad, 7, 0));
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
}
static void docs_compare(FILE *file, const char *expected, unsigned line_number) {
    char line[1024];
    if (!docs_line(file, line, sizeof(line)) || strcmp(line, "```text") != 0) {
        (void)fprintf(stderr, "docs/excel-xll.md:%u: expected text fence\n", line_number + 1); check(0); return;
    }
    for (size_t i = 0; i < 4; ++i) {
        line[0] = '\0';
        if (!docs_line(file, line, sizeof(line)) || strcmp(line, expected + i * 512) != 0) {
            (void)fprintf(stderr, "docs/excel-xll.md:%u: first differing line\n  document: %s\n  XLL: %s\n",
                          line_number + 2 + (unsigned)i, line, expected + i * 512); check(0); return;
        }
    }
    if (!docs_line(file, line, sizeof(line)) || strcmp(line, "```") != 0) {
        (void)fprintf(stderr, "docs/excel-xll.md:%u: expected closing fence, found: %s\n", line_number + 6, line);
        check(0);
    }
}
static void docs_check(HMODULE module) {
    char expected[4][512] = {{0}}; docs_examples(module, expected);
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)fprintf(stderr, "docs/excel-xll.md: cannot open document\n"); check(0); return; }
    unsigned documented[UDF_COUNT] = {0}; unsigned marker = 0; unsigned line_number = 0;
    char line[1024];
    while (docs_line(file, line, sizeof(line))) {
        ++line_number;
        for (size_t i = 0; i < UDF_COUNT; ++i) {
            char name[80]; (void)snprintf(name, sizeof(name), "| `INTERP.%s` |", ids[i]);
            if (strncmp(line, name, strlen(name)) == 0) { ++documented[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++marker; docs_compare(file, (const char *)expected, line_number); line_number += 6;
        }
    }
    check(ferror(file) == 0); check(fclose(file) == 0); check(marker == 1);
    for (size_t i = 0; i < UDF_COUNT; ++i) {
        if (seen[i] != 1 || documented[i] != 1) {
            (void)fprintf(stderr, "docs/excel-xll.md: INTERP.%s registered %u times, documented %u times\n",
                          ids[i], seen[i], documented[i]); check(0);
        }
    }
}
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
/* Given x, y, d and sorted t, when the batch UDFs run, then each value equals the C export bit for bit, and bad input gives #NUM!. */
static void sorted_udfs(HMODULE module) {
    const double x[] = {0, 1, 2, 3}; const double y[] = {1, 3, 2, 5}; const double d[] = {2, 0.5, 0.5, 3};
    const double t[] = {0, 0.25, 1, 1.5, 2.75, 3}; const double late[] = {0.5, 3.5}; const double bad_t[] = {1, 0.5};
    double expected[6]; double out[6];
    rm_interp_curve line = {x, y, NULL, 4, 0}; rm_interp_curve cubic = {x, y, d, 4, 0};
    XLOPER12 cx[4]; XLOPER12 cy[4]; XLOPER12 cd[4]; XLOPER12 ct[6]; XLOPER12 cl[2]; XLOPER12 cb[2];
    XLOPER12 vx = operand(x, 4, cx); XLOPER12 vy = operand(y, 4, cy); XLOPER12 vd = operand(d, 4, cd);
    XLOPER12 vt = operand(t, 6, ct); XLOPER12 vl = operand(late, 2, cl); XLOPER12 vb = operand(bad_t, 2, cb);
    LinearBatch linear_fn = NULL; CubicBatch cubic_fn = NULL;
    LOAD(linear_fn, module, "xll_linear_values_sorted"); LOAD(cubic_fn, module, "xll_cubic_values_sorted");
    if (linear_fn == NULL || cubic_fn == NULL) { return; }
    check(rm_interp_linear_values_sorted(&line, t, 6, expected, NULL) == 0);
    check(equal_output(linear_fn(&vx, &vy, &vt, 0), 0, expected, 6));
    check(rm_interp_cubic_values_sorted(&cubic, t, 6, out, NULL) == 0);
    check(equal_output(cubic_fn(&vx, &vy, &vd, &vt, 0), 0, out, 6));
    line.extrapolate = 1; cubic.extrapolate = 1;
    check(rm_interp_linear_values_sorted(&line, late, 2, expected, NULL) == 0);
    check(equal_output(linear_fn(&vx, &vy, &vl, 1), 0, expected, 2));
    check(rm_interp_cubic_values_sorted(&cubic, late, 2, out, NULL) == 0);
    check(equal_output(cubic_fn(&vx, &vy, &vd, &vl, 1), 0, out, 2));
    result(linear_fn(&vx, &vy, &vl, 0), 0, xlerrNum);
    result(linear_fn(&vx, &vy, &vb, 0), 0, xlerrNum);
    result(linear_fn(&vx, &vy, &vt, 2), 0, xlerrNum);
    result(cubic_fn(&vx, &vy, &vy, &vb, 0), 0, xlerrNum);
    result(cubic_fn(&vx, &vy, &vt, &vt, 0), 0, xlerrNum);
}
/* Given a cubic on 7 knots, when the rational UDFs run, then each value is within 1e-11 (derivative 1e-9) of the cubic, and bad input gives #NUM!. */
typedef XLOPER12 *(WINAPI *RationalWeights)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *RationalEval)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *RationalFh)(XLOPER12 *, XLOPER12 *, double, double, double);
static int near_value(const XLOPER12 *v, double want, double tolerance) {
    return v != NULL && v->xltype == xltypeNum && v->val.num - want <= tolerance && want - v->val.num <= tolerance;
}
static void rational_udfs(HMODULE module) {
    const double x[] = {0.0, 0.3, 0.5, 1.1, 1.4, 2.0, 2.7}; double y[7]; double w[7];
    for (size_t i = 0; i < 7; ++i) { y[i] = 1.0 - 2.0 * x[i] + 0.5 * x[i] * x[i] - x[i] * x[i] * x[i]; }
    const double t = 1.25; const double p = 1.0 - 2.0 * t + 0.5 * t * t - t * t * t; const double dp = -2.0 + t - 3.0 * t * t;
    XLOPER12 cx[7]; XLOPER12 cy[7]; XLOPER12 cw[7];
    XLOPER12 vx = operand(x, 7, cx); XLOPER12 vy = operand(y, 7, cy);
    RationalWeights weights_fn = NULL; RationalEval eval_fn = NULL; RationalEval derivative_fn = NULL; RationalFh fh_fn = NULL;
    LOAD(weights_fn, module, "xll_floater_hormann_weights"); LOAD(eval_fn, module, "xll_barycentric_rational_eval");
    LOAD(derivative_fn, module, "xll_barycentric_rational_derivative"); LOAD(fh_fn, module, "xll_floater_hormann");
    if (weights_fn == NULL || eval_fn == NULL || derivative_fn == NULL || fh_fn == NULL) { return; }
    check(rm_interp_floater_hormann_weights(x, 7, 3, w, NULL) == 0);
    check(equal_output(weights_fn(&vx, 3), 0, w, 7));
    XLOPER12 vw = operand(w, 7, cw);
    check(near_value(eval_fn(&vx, &vy, &vw, t, 0), p, 1e-11));
    check(near_value(derivative_fn(&vx, &vy, &vw, t, 0), dp, 1e-9));
    check(near_value(fh_fn(&vx, &vy, 3, t, 0), p, 1e-11));
    check(near_value(fh_fn(&vx, &vy, 3, 2.9, 1), 1.0 - 2.0 * 2.9 + 0.5 * 2.9 * 2.9 - 2.9 * 2.9 * 2.9, 1e-9));
    { const double ex[] = {0, 1, 2, 3, 4}; const double ey[] = {0, 1, 4, 9, 16}; XLOPER12 ax[5]; XLOPER12 ay[5];
      XLOPER12 wx = operand(ex, 5, ax); XLOPER12 wy = operand(ey, 5, ay);
      check(near_value(fh_fn(&wx, &wy, 4, 2.5, 0), 6.25, 1e-12)); } /* the example of docs/excel-xll.md */
    result(fh_fn(&vx, &vy, 3, 9, 0), 0, xlerrNum);
    result(fh_fn(&vx, &vy, 7, t, 0), 0, xlerrNum);
    result(fh_fn(&vx, &vy, 3, t, 2), 0, xlerrNum);
    result(eval_fn(&vx, &vy, &vx, 9, 0), 0, xlerrNum);
    result(weights_fn(&vx, 7), 0, xlerrNum);
    result(derivative_fn(&vx, &vy, NULL, t, 0), 0, xlerrNum);
}
/* The array functions: one call of every function with a missing first operand (#NUM!), the reference weights of
 * tests/fd_weights_data and tests/uncertain_data read in place at the tolerance of their Rust tests, and parity
 * with the C library for one call of each family. */
typedef XLOPER12 *(WINAPI *Any1)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *Any2)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Any3)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Any4)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Any5)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Any6)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Any7)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
static XLOPER12 *call_any(HMODULE module, const char *symbol, size_t k, XLOPER12 **v) {
    FARPROC proc = GetProcAddress(module, symbol); check(proc != NULL); if (proc == NULL) { return NULL; }
    switch (k) {
    case 1: { Any1 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(v[0]); }
    case 2: { Any2 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(v[0], v[1]); }
    case 3: { Any3 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(v[0], v[1], v[2]); }
    case 4: { Any4 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(v[0], v[1], v[2], v[3]); }
    case 5: { Any5 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(v[0], v[1], v[2], v[3], v[4]); }
    case 6: { Any6 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(v[0], v[1], v[2], v[3], v[4], v[5]); }
    default: { Any7 f; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(v[0], v[1], v[2], v[3], v[4], v[5], v[6]); }
    }
}
static size_t list_numbers(char *text, double *out, size_t capacity) {
    size_t n = 0; char *next = text;
    while (next != NULL && *next != '\0' && n < capacity) {
        char *semi = strchr(next, ';'); if (semi != NULL) { *semi = '\0'; }
        out[n++] = strtod(next, NULL); next = semi == NULL ? NULL : semi + 1;
    }
    return n;
}
static int near_vector(const XLOPER12 *out, const double *want, size_t n, double scale, double tol) {
    if (out == NULL) { return 0; }
    if (n == 1 && out->xltype == xltypeNum) { return fabs(out->val.num - want[0]) <= tol * scale; }
    if (out->xltype != xltypeMulti || out->val.array.columns != (int32_t)n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &out->val.array.lparray[i];
        if (cell->xltype != xltypeNum || !(fabs(cell->val.num - want[i]) <= tol * scale)) { return 0; }
    }
    return 1;
}
/* Split a tab-separated line in place into at most 6 fields; the result is the field count. */
static size_t split_tabs(char *line, char **f) {
    size_t k = 0; char *p = line;
    while (k < 6) { f[k++] = p; char *tab = strchr(p, '\t'); if (tab == NULL) { break; } *tab = '\0'; p = tab + 1; }
    return k;
}
/* One row of tests/fd_weights_data/fd_weights.tsv: x0, nodes, order, weights. */
static void fd_row(HMODULE module, char **f) {
    double a[2048]; double want[2048]; double scalar[2] = {0, 0}; XLOPER12 c1[2048]; XLOPER12 s1; XLOPER12 s2;
    size_t nn = list_numbers(f[2], a, 2048); size_t nw = list_numbers(f[4], want, 2048);
    scalar[0] = strtod(f[1], NULL); scalar[1] = strtod(f[3], NULL);
    XLOPER12 x0 = operand(scalar, 1, &s1); XLOPER12 nodes = operand(a, nn, c1); XLOPER12 order = operand(scalar + 1, 1, &s2);
    XLOPER12 *v[] = {&x0, &nodes, &order}; const XLOPER12 *got = call_any(module, "xll_fd_weights", 3, v);
    double big = 0; for (size_t i = 0; i < nw; ++i) { big = fmax(big, fabs(want[i])); }
    check(near_vector(got, want, nw, big, 1e-12));
}
/* One row of tests/uncertain_data/weights.tsv: kind, nodes, query, weights. */
static void influence_row(HMODULE module, char **f) {
    double a[2048]; double want[2048]; double scalar[2] = {0, 0}; XLOPER12 c1[2048]; XLOPER12 s1;
    const XLOPER12 *got = NULL;
    size_t nx = list_numbers(f[2], a, 2048); size_t nw = list_numbers(f[4], want, 2048); scalar[0] = strtod(f[3], NULL);
    XLOPER12 x = operand(a, nx, c1); XLOPER12 q = operand(scalar, 1, &s1);
    if (strcmp(f[0], "linear") == 0) { XLOPER12 *v[] = {&x, &q}; got = call_any(module, "xll_influence_weights_linear", 2, v); }
    else { const double e[] = {strcmp(f[0], "natural") == 0 ? 1.0 : 0.0, 0, 0}; XLOPER12 c3[3]; XLOPER12 end = operand(e, 3, c3); XLOPER12 *v[] = {&x, &end, &q}; got = call_any(module, "xll_influence_weights_cubic", 3, v); }
    double scale = 1; for (size_t i = 0; i < nw; ++i) { scale = fmax(scale, 1 + fabs(want[i])); }
    check(near_vector(got, want, nw, scale, 1e-12));
}
static void more_reference(HMODULE module, const char *path, int influence) {
    FILE *file = fopen(path, "r"); check(file != NULL); if (file == NULL) { return; }
    static char line[65536]; unsigned rows = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (line[0] == '#') { continue; }
        char *eol = strpbrk(line, "\r\n"); if (eol != NULL) { *eol = '\0'; }
        char *f[6] = {NULL};
        if (split_tabs(line, f) < 5) { check(0); continue; }
        ++rows;
        if (!influence) { fd_row(module, f); continue; }
        if (strcmp(f[0], "linear") == 0 || strcmp(f[0], "not_a_knot") == 0 || strcmp(f[0], "natural") == 0) { influence_row(module, f); }
    }
    check(rows >= 60 || !influence); check(rows >= 100 || influence); check(fclose(file) == 0);
}
static void more_udfs(HMODULE module) {
    unsigned called = 0;
    for (size_t i = 0; i < UDF_COUNT; ++i) {
        if (strncmp(types[i], "QQ", 2) != 0 || strchr(types[i], 'C') != NULL || strchr(types[i], 'B') != NULL) { continue; }
        size_t k = strlen(types[i]) - 2; if (k < 1 || k > 7) { continue; }
        XLOPER12 *none[7] = {NULL, NULL, NULL, NULL, NULL, NULL, NULL};
        const XLOPER12 *answer = call_any(module, procedures[i], k, none);
        if (answer == NULL || answer->xltype != xltypeErr || answer->val.err != xlerrNum) { (void)fprintf(stderr, "no error for %s\n", procedures[i]); check(0); }
        ++called;
    }
    check(called >= 50);
    more_reference(module, "tests/fd_weights_data/fd_weights.tsv", 0);
    more_reference(module, "tests/uncertain_data/weights.tsv", 1);
    const double x[] = {0, 1, 2, 3, 4}; const double y[] = {1, 3, 2, 5, 4}; const double u[] = {0.1, 0.1, 0.2, 0.1, 0.1};
    const double q[] = {2.5}; double want[3]; double work[20]; int32_t sw = 0; XLOPER12 cx[5]; XLOPER12 cy[5]; XLOPER12 cu[5]; XLOPER12 cq[1];
    XLOPER12 vx = operand(x, 5, cx); XLOPER12 vy = operand(y, 5, cy); XLOPER12 vu = operand(u, 5, cu); XLOPER12 vq = operand(q, 1, cq);
    check(rm_interp_pchip_u(x, 5, y, 5, u, 5, q[0], work, 20, want, &sw, NULL) == 0); want[2] = (double)sw;
    XLOPER12 *w4[] = {&vx, &vy, &vu, &vq}; check(equal_output(call_any(module, "xll_pchip_u", 4, w4), 0, want, 3));
    check(rm_interp_linear_u(x, 5, y, 5, u, 5, q[0], want, NULL) == 0);
    check(equal_output(call_any(module, "xll_linear_u", 4, w4), 0, want, 2));
    double sum = 0; check(rm_interp_noise_gain(u, 5, &sum, NULL) == 0);
    XLOPER12 *w1[] = {&vu}; check(equal_output(call_any(module, "xll_noise_gain", 1, w1), 0, &sum, 1));
    /* A length mismatch and a bad count give #NUM! or #VALUE! in the way of the other functions. */
    XLOPER12 short_u = operand(u, 3, cu); XLOPER12 *bad[] = {&vx, &vy, &short_u, &vq};
    const XLOPER12 *answer = call_any(module, "xll_linear_u", 4, bad);
    check(answer != NULL && answer->xltype == xltypeErr);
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
    check(open() == 1); check(registrations == UDF_COUNT);
    for (size_t i = 0; i < UDF_COUNT; ++i) {
        if (seen[i] != 1 || GetProcAddress(module, procedures[i]) == NULL) { (void)fprintf(stderr, "missing UDF row: rm_interp_%s\n", procedures[i] + 4); check(0); }
    }
    docs_check(module);
    new_udfs(module);
    sorted_udfs(module);
    rational_udfs(module);
    more_udfs(module);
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
