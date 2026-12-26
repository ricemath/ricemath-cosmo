/* Part of the harness translation unit: replay the recorded values through the XLL. */
#ifndef RICEMATH_XLL_TEST_REPLAY_H
#define RICEMATH_XLL_TEST_REPLAY_H
#include "xll_abi.h"
#include "ricemath_cosmo.h"
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <inttypes.h>
#include <errno.h>
#include <minwindef.h>
#include <libloaderapi.h>
#ifndef TYPES_C
#define TYPES_C L"QQ$"
#define TYPES_CZ L"QQB$"
#define TYPES_CZZ L"QQBB$"
#endif

#define TYPES_B2 L"QBB$"
#define TYPES_B5 L"QBBBBB$"
#define TYPES_C4 L"QQBBBB$"
#define TYPES_C6 L"QQBBBBBB$"
enum Shape { C, CZ, CZZ, C4, C6, B2, B5 };
typedef int32_t (*CoreB2)(double, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*CoreB5)(double, double, double, double, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*CoreC)(const rm_cosmo_params *, double *, rm_cosmo_error_detail *);
typedef int32_t (*CoreCZ)(const rm_cosmo_params *, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*CoreCZZ)(const rm_cosmo_params *, double, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*CoreC4)(const rm_cosmo_params *, double, double, double, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*CoreC6)(const rm_cosmo_params *, double, double, double, double, double, double, double *, rm_cosmo_error_detail *);
static const struct {
    const char *symbol;
    const XCHAR *proc, *name, *help, *types;
    enum Shape shape;
    union { CoreC C; CoreCZ CZ; CoreCZZ CZZ; CoreC4 C4; CoreC6 C6; CoreB2 B2; CoreB5 B5; } core;
} rows[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, L"xll_" L## #fn, L"COSMO." L## #id, L##help, TYPES_##shape, shape, {.shape = rm_cosmo_##fn}},
#include "udf_list.h"
#undef UDF
};
static XLOPER12 *invoke_structure(FARPROC address, enum Shape shape, XLOPER12 *c, const double *a)
{
    typedef XLOPER12 *(WINAPI *Fn4)(XLOPER12 *, double, double, double, double);
    typedef XLOPER12 *(WINAPI *Fn6)(XLOPER12 *, double, double, double, double, double, double);
    if (shape == B2 || shape == B5) {
        typedef XLOPER12 *(WINAPI *Fb2)(double, double);
        typedef XLOPER12 *(WINAPI *Fb5)(double, double, double, double, double);
        Fb2 f2 = NULL; Fb5 f5 = NULL;
        if (shape == B2) { memcpy((void *)&f2, (const void *)&address, sizeof f2); return f2(a[0], a[1]); }
        memcpy((void *)&f5, (const void *)&address, sizeof f5);
        return f5(a[0], a[1], a[2], a[3], a[4]);
    }
    if (shape == C4) {
        Fn4 fn = NULL;
        memcpy((void *)&fn, (const void *)&address, sizeof fn);
        return fn(c, a[0], a[1], a[2], a[3]);
    }
    Fn6 fn = NULL;
    memcpy((void *)&fn, (const void *)&address, sizeof fn);
    return fn(c, a[0], a[1], a[2], a[3], a[4], a[5]);
}
static XLOPER12 *invoke(FARPROC address, enum Shape shape, XLOPER12 *c, double a, double b)
{
    typedef XLOPER12 *(WINAPI *FnC)(XLOPER12 *);
    typedef XLOPER12 *(WINAPI *FnCZ)(XLOPER12 *, double);
    typedef XLOPER12 *(WINAPI *FnCZZ)(XLOPER12 *, double, double);
    FnC f0 = NULL; FnCZ f1 = NULL; FnCZZ f2 = NULL;
    switch (shape) {
    case C: memcpy((void *)&f0, (const void *)&address, sizeof f0); return f0(c);
    case CZ: memcpy((void *)&f1, (const void *)&address, sizeof f1); return f1(c, a);
    case B2: { const double v[] = {a, b}; return invoke_structure(address, shape, c, v); }
    case B5: { const double v[] = {a, 0.3, 0.05, 0.7, 2.725}; return invoke_structure(address, shape, c, v); }
    case C4: { const double v[] = {a, b, 0.05, 2.725}; return invoke_structure(address, shape, c, v); }
    case C6: { const double v[] = {a, b, 0.96, 25000, 0.05, 2.725}; return invoke_structure(address, shape, c, v); }
    case CZZ: memcpy((void *)&f2, (const void *)&address, sizeof f2); return f2(c, a, b);
    }
    return NULL;
}
static int mapped_error(int status)
{
    const int kind = rm_cosmo_error_kind(status);
    return kind == RM_COSMO_INVALID_INPUT || kind == RM_COSMO_NO_VALUE ? xlerrNum : xlerrValue;
}
static int same_result(const XLOPER12 *got, int status, uint64_t expected)
{
    if (got == NULL) { return 0; }
    if (status != 0) { return got->xltype == xltypeErr && got->val.err == mapped_error(status); }
    uint64_t actual = 0;
    memcpy(&actual, &got->val.num, sizeof actual);
    return got->xltype == xltypeNum && actual == expected;
}
static int parse_bits(const char *s, uint64_t *bits)
{
    if (strlen(s) != 16 || strspn(s, "0123456789abcdef") != 16) { return 0; }
    char *end = NULL;
    *bits = strtoull(s, &end, 16);
    return *end == '\0';
}
static int replay_row(HMODULE dll, char **fields)
{
    size_t i = 0;
    while (i < sizeof rows / sizeof rows[0] && strcmp(rows[i].symbol + 4, fields[2]) != 0) { ++i; }
    if (i == sizeof rows / sizeof rows[0]) { return -1; }
    FARPROC address = GetProcAddress(dll, rows[i].symbol);
    if (address == NULL) { return 0; }
    double args[11] = {0};
    size_t n = 0;
    char *context = NULL;
    for (const char *s = strtok_s(fields[4], ",", &context); s != NULL; s = strtok_s(NULL, ",", &context)) {
        uint64_t bits = 0;
        if (n == 11 || !parse_bits(s, &bits)) { return 0; }
        memcpy(&args[n++], &bits, sizeof bits);
    }
    if (n < 9) { return 0; }
    const size_t order[] = {2, 3, 4, 5, 6, 1, 7, 8, 0};
    XLOPER12 cells[9];
    for (size_t j = 0; j < 9; ++j) { cells[j] = (XLOPER12){.val.num = args[order[j]], .xltype = xltypeNum}; }
    XLOPER12 range = {.val.array = {cells, 1, 9}, .xltype = xltypeMulti};
    char *end = NULL;
    errno = 0;
    const long status = strtol(fields[5], &end, 10);
    uint64_t expected = 0;
    if (errno != 0 || end == fields[5] || *end != '\0' || status < 0 || status > 255) { return 0; }
    if (status == 0 ? !parse_bits(fields[6], &expected) : strcmp(fields[6], "-") != 0) { return 0; }
    return same_result(invoke(address, rows[i].shape, &range, args[9], args[10]), (int)status, expected);
}
static size_t split_fields(char *line, char *fields[8])
{
    char *context = NULL;
    size_t n = 0;
    for (char *s = strtok_s(line, "\t\r\n", &context); s != NULL; s = strtok_s(NULL, "\t\r\n", &context)) {
        if (n == 8) { return 0; }
        fields[n++] = s;
    }
    return n;
}
static int parse_end(const char *line, unsigned long *count)
{
    char *end = NULL;
    errno = 0;
    *count = strtoul(line + 4, &end, 10);
    return errno == 0 && end != line + 4 && (*end == '\n' || *end == '\0');
}
static int replay(HMODULE dll, const char *path)
{
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "Missing results file: %s\n", path); return 1; }
    char line[4096];
    unsigned total = 0;
    unsigned replayed = 0;
    unsigned skipped = 0;
    unsigned other = 0;
    unsigned differences = 0;
    unsigned long end_count = 0;
    int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0 && !ended) {
            ended = parse_end(line, &end_count); continue;
        }
        char *fields[8] = {0};
        const size_t n = split_fields(line, fields);
        if (ended || n != 8 || strcmp(fields[0], "R") != 0) { ++differences; continue; }
        ++total;
        if (strcmp(fields[1], "f32") == 0) { ++other; continue; }
        const int match = strcmp(fields[1], "f64") == 0 ? replay_row(dll, fields) : 0;
        if (match < 0) { ++skipped; continue; }
        ++replayed;
        if (!match && ++differences <= 10) { fprintf(stderr, "XLL difference: %s %s\n", fields[2], fields[3]); }
    }
    const int bad = ferror(file) || !ended || total != end_count || replayed == 0;
    (void)fclose(file);
    printf("XLL replay: %u rows, %u unregistered, %u f32, %u differences\n", replayed, skipped, other, differences);
    return bad || differences != 0;
}
/* Functions of the C header that the XLL does not have yet (a later task). */
static const char *const not_in_xll[] = {
    "proper_kpc_per_arcsec", "lookback_time_between", "survey_comoving_volume", "virial_overdensity_bn98",
    "halo_radius_kpc", "halo_mass_msun", "luminosity_erg_s", "flux_erg_s_cm2", "band_luminosity_erg_s",
};
static int check_coverage(const char *fixtures)
{
    char path[4096];
    if (snprintf(path, sizeof path, "%s/../../capi/include/ricemath_cosmo.h", fixtures) >= (int)sizeof path) { return 1; }
    FILE *file = fopen(path, "r");
    if (file == NULL) { return 1; }
    char line[1024];
    char name[128];
    int missing = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (sscanf(line, "int32_t rm_cosmo_%127[^ (]", name) != 1 || strstr(line, "(const rm_cosmo_params *params, double") == NULL) { continue; }
        int later = 0;
        for (size_t k = 0; k < sizeof not_in_xll / sizeof not_in_xll[0]; ++k) { later |= strcmp(not_in_xll[k], name) == 0; }
        if (later) { continue; }
        size_t i = 0;
        while (i < sizeof rows / sizeof rows[0] && strcmp(rows[i].symbol + 4, name) != 0) { ++i; }
        if (i == sizeof rows / sizeof rows[0]) { fprintf(stderr, "Missing UDF row: rm_cosmo_%s\n", name); ++missing; }
    }
    const int bad = ferror(file);
    (void)fclose(file);
    return missing != 0 || bad;
}
#endif
