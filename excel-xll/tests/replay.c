/* Fixture trace replay through the loaded Excel entry points.
 * harness.c includes this unit after it defines check, LOAD, Checker and Interval.
 * When the unit is compiled on its own (lint), the block below declares them. */
#include "xll_abi.h"
#include "ricemath_interp.h"
#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifndef LOAD
void check(int ok);
typedef XLOPER12 *(WINAPI *Checker)(const XCHAR *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Interval)(XLOPER12 *, double);
#define LOAD(target, module, name) do { FARPROC proc = GetProcAddress(module, name); \
    memcpy((void *)&(target), (const void *)&proc, sizeof(target)); check((target) != NULL); } while (0)
#define REPLAY_UNIT_SHARED __attribute__((unused))
#else
#define REPLAY_UNIT_SHARED
#endif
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
/* Trace line of a curve call: [a, b,] or [t,] then n, x (n), y (n), [d (n)]; the rule is the extrapolate code of the evaluations. */
REPLAY_UNIT_SHARED static XLOPER12 *invoke_curve(HMODULE module, const char *name, const double *a, size_t count, int rule) {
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
REPLAY_UNIT_SHARED static XLOPER12 *invoke(HMODULE module, const char *name, const double *a, size_t count, int rule) {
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
REPLAY_UNIT_SHARED static int equal_output(const XLOPER12 *out, int status, const double *expected, size_t n) {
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
REPLAY_UNIT_SHARED static void replay(HMODULE module, const char *path) {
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
