/* Documentation contract and fixture replay for the console host. */
#ifndef XLL_TEST_UNIT
/* Compiled alone, this unit builds the console host, which includes it with its declarations. */
#include "harness.c"
#else
static int docs_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    line[strcspn(line, "\r\n")] = '\0'; return 1;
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
#endif
