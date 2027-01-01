/* Part of the harness translation unit: check the guide against registered IDs and live exports. */
#ifndef RICEMATH_XLL_TEST_DOCS_H
#define RICEMATH_XLL_TEST_DOCS_H
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "replay.h" /* rows and invoke */
/* Defined in halo.h: count a table row of a sets and halos function (1 when the row is one of them). */
static int halo_doc_row(const char *line);
static int catalog_doc_row(const char *line);
static int docs_example(HMODULE dll, char output[4][256])
{
    const double values[] = {70, 0.3, 0.7, 0, 0, 0, -1, 0, 1};
    XLOPER12 cells[9];
    for (size_t i = 0; i < 9; ++i) {
        cells[i] = (XLOPER12){.val.num = values[i], .xltype = xltypeNum};
    }
    XLOPER12 range = {.val.array = {cells, 1, 9}, .xltype = xltypeMulti};
    static const struct { const char *symbol, *label, *unit; double z; } examples[] = {
        {"xll_luminosity_distance", "COSMO.LUMINOSITY_DISTANCE(c,1)", "Mpc", 1},
        {"xll_age", "COSMO.AGE(c,0)", "Gyr", 0},
        {"xll_hubble_parameter", "COSMO.HUBBLE_PARAMETER(c,1)", "km/s/Mpc", 1},
        {"xll_distance_modulus", "COSMO.DISTANCE_MODULUS(c,0)", "", 0}
    };
    for (size_t i = 0; i < 4; ++i) {
        FARPROC address = GetProcAddress(dll, examples[i].symbol);
        if (address == NULL) { return 1; }
        const XLOPER12 *result = invoke(address, CZ, &range, examples[i].z, 0);
        if (i < 3 && result->xltype == xltypeNum) {
            (void)snprintf(output[i], 256, "%s = %.12g %s", examples[i].label, result->val.num, examples[i].unit);
        } else if (i == 3 && result->xltype == xltypeErr && result->val.err == xlerrNum) {
            (void)snprintf(output[i], 256, "%s = #NUM!", examples[i].label);
        } else {
            fprintf(stderr, "XLL docs: unexpected result for %s\n", examples[i].symbol);
            return 1;
        }
        puts(output[i]);
    }
    return 0;
}
static int docs_difference(unsigned line, const char *expected, const char *found)
{
    fprintf(stderr, "XLL docs line %u differs:\n  expected: %s\n  found: %s\n", line, expected, found);
    return 1;
}
static int docs_table_row(const char *line, unsigned *covered, unsigned number)
{
    if (strncmp(line, "| `COSMO.", 9) != 0) { return 0; }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        char prefix[256];
        (void)snprintf(prefix, sizeof prefix, "| `%ls` |", rows[i].name);
        if (strncmp(line, prefix, strlen(prefix)) == 0) { ++covered[i]; return 0; }
    }
    if (halo_doc_row(line) != 0 || catalog_doc_row(line) != 0) { return 0; }
    return docs_difference(number, "a registered Excel ID", line);
}
static int docs_read(FILE *file, const char *const *expected, unsigned *covered)
{
    char line[2048];
    unsigned number = 0;
    size_t next = 0;
    int marked = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        ++number;
        line[strcspn(line, "\r\n")] = '\0';
        if (marked != 0 && next < 6) {
            if (strcmp(line, expected[next]) != 0) { return docs_difference(number, expected[next], line); }
            ++next;
            continue;
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            if (marked != 0) { return docs_difference(number, "one example marker", line); }
            marked = 1;
        }
        if (docs_table_row(line, covered, number) != 0) { return 1; }
    }
    if (ferror(file)) { return 1; }
    if (next != 6) { return docs_difference(number + 1, "complete marked example block", "end of document"); }
    return 0;
}
static int check_docs(HMODULE dll)
{
    char output[4][256];
    if (docs_example(dll, output) != 0) { return 1; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "XLL docs: missing docs/excel-xll.md\n"); return 1; }
    unsigned covered[sizeof rows / sizeof rows[0]] = {0};
    const char *expected[] = {"```text", output[0], output[1], output[2], output[3], "```"};
    const int bad = docs_read(file, expected, covered);
    (void)fclose(file);
    if (bad != 0) { return 1; }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (covered[i] != 1) {
            fprintf(stderr, "XLL docs: %ls must appear once in the function table (found %u)\n", rows[i].name, covered[i]);
            return 1;
        }
    }
    puts("XLL docs: function table and example match");
    return 0;
}
#endif
