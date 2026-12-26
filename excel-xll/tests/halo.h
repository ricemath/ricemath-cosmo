/* Part of the harness translation unit: sets and halos functions.
 * The halo and NFW functions are compared with tests/data/halo.tsv (read in place) with the tolerance
 * of tests/halo.rs: |got - oracle| <= k * epsilon * |oracle|. The other functions are compared with the
 * C library and with identities of tests/parameter_sets.rs. Each function has an invalid-input test. */
#ifndef RICEMATH_XLL_TEST_HALO_H
#define RICEMATH_XLL_TEST_HALO_H
#include <float.h>
#include <math.h>
enum HShape { HS_CZ, HS_CZZ, HS_C3, HS_N3, HS_N4, HS_K2, HS_K1 };
#define HT_CZ L"QQB$"
#define HT_CZZ L"QQBB$"
#define HT_C3 L"QQBBB$"
#define HT_N3 L"QBBB$"
#define HT_N4 L"QBBBB$"
#define HT_K2 L"QQBB$"
#define HT_K1 L"QQ$"
static const struct { const char *symbol; const XCHAR *proc, *name, *help, *types; enum HShape shape; } hrows[] = {
#define HUDF(fn, id, shape, labels, help) {"xll_" #fn, L"xll_" L## #fn, L"COSMO." L## #id, L##help, HT_##shape, HS_##shape},
#include "udf_halo.h"
#undef HUDF
};
#define HCOUNT (sizeof hrows / sizeof hrows[0])
static unsigned seen_h[HCOUNT];
/* Return 1 when a registration call is for a sets and halos function (and check its text). */
static int halo_record(XLOPER12 **args)
{
    for (size_t i = 0; i < HCOUNT; ++i) {
        if (equal_text(args[3], hrows[i].name)) {
            ++seen_h[i];
            if (!equal_text(args[1], hrows[i].proc) || !equal_text(args[9], hrows[i].help) || !equal_text(args[2], hrows[i].types)) { ++failures; }
            return 1;
        }
    }
    return 0;
}
static XLOPER12 *call_h(FARPROC address, enum HShape shape, XLOPER12 *first, const double *v)
{
    typedef XLOPER12 *(WINAPI *F1)(XLOPER12 *);
    typedef XLOPER12 *(WINAPI *F2)(XLOPER12 *, double);
    typedef XLOPER12 *(WINAPI *F3)(XLOPER12 *, double, double);
    typedef XLOPER12 *(WINAPI *F4)(XLOPER12 *, double, double, double);
    typedef XLOPER12 *(WINAPI *G3)(double, double, double);
    typedef XLOPER12 *(WINAPI *G4)(double, double, double, double);
    F1 f1 = NULL; F2 f2 = NULL; F3 f3 = NULL; F4 f4 = NULL; G3 g3 = NULL; G4 g4 = NULL;
    switch (shape) {
    case HS_K1: memcpy((void *)&f1, (const void *)&address, sizeof f1); return f1(first);
    case HS_CZ: memcpy((void *)&f2, (const void *)&address, sizeof f2); return f2(first, v[0]);
    case HS_CZZ: case HS_K2: memcpy((void *)&f3, (const void *)&address, sizeof f3); return f3(first, v[0], v[1]);
    case HS_C3: memcpy((void *)&f4, (const void *)&address, sizeof f4); return f4(first, v[0], v[1], v[2]);
    case HS_N3: memcpy((void *)&g3, (const void *)&address, sizeof g3); return g3(v[0], v[1], v[2]);
    case HS_N4: memcpy((void *)&g4, (const void *)&address, sizeof g4); return g4(v[0], v[1], v[2], v[3]);
    }
    return NULL;
}
static size_t halo_index(const char *name)
{
    size_t i = 0;
    while (i < HCOUNT && strcmp(hrows[i].symbol + 4, name) != 0) { ++i; }
    return i;
}
static int halo_has(const char *name) { return halo_index(name) != HCOUNT; }
static unsigned halo_doc_seen[HCOUNT];
static int halo_doc_row(const char *line)
{
    for (size_t i = 0; i < HCOUNT; ++i) {
        char prefix[256];
        (void)snprintf(prefix, sizeof prefix, "| `%ls` |", hrows[i].name);
        if (strncmp(line, prefix, strlen(prefix)) == 0) { ++halo_doc_seen[i]; return 1; }
    }
    return 0;
}
static XLOPER12 halo_text(const char *s, XCHAR storage[64])
{
    const size_t n = strlen(s);
    for (size_t i = 0; i < n; ++i) { storage[i + 1] = (XCHAR)(unsigned char)s[i]; }
    storage[0] = (XCHAR)n;
    return (XLOPER12){.val.str = storage, .xltype = xltypeStr};
}
/* One row of tests/data/halo.tsv: function, type, key, a1..a5, value, k. */
static int halo_reference_row(HMODULE dll, char **f, unsigned *count)
{
    const size_t i = halo_index(f[0]);
    if (i == HCOUNT) { return strcmp(f[0], "tinker_alpha") == 0 ? 0 : 1; }
    FARPROC address = GetProcAddress(dll, hrows[i].symbol);
    if (address == NULL) { return 1; }
    double a[5];
    for (size_t j = 0; j < 5; ++j) { a[j] = strcmp(f[3 + j], "-") == 0 ? 0 : strtod(f[3 + j], NULL); }
    const double oracle = strtod(f[8], NULL);
    const double k = strtod(f[9], NULL);
    XCHAR storage[64];
    XLOPER12 key = halo_text(f[2], storage);
    const double cells_v[9] = {a[0], a[1], 1 - a[1], 0, 0, 0, -1, 0, 0};
    XLOPER12 cells[9];
    for (size_t j = 0; j < 9; ++j) { cells[j] = (XLOPER12){.val.num = cells_v[j], .xltype = xltypeNum}; }
    // cppcheck-suppress unreadVariable
    XLOPER12 range = {.val.array = {cells, 1, 9}, .xltype = xltypeMulti};
    const XLOPER12 *got = NULL;
    if (hrows[i].shape == HS_K2) { const double v[] = {a[0], a[1]}; got = call_h(address, HS_K2, &key, v); }
    else if (hrows[i].shape == HS_CZ) { const double v[] = {a[2]}; got = call_h(address, HS_CZ, &range, v); }
    else if (hrows[i].shape == HS_C3) { const double v[] = {a[2], a[3], a[4]}; got = call_h(address, HS_C3, &range, v); }
    else { got = call_h(address, hrows[i].shape, NULL, a); }
    ++*count;
    if (got == NULL || got->xltype != xltypeNum || fabs(got->val.num - oracle) > k * DBL_EPSILON * fabs(oracle)) {
        fprintf(stderr, "XLL halo difference: %s %s type %u got %.17g want %.17g a %g %g %g %g %g\n", f[0], f[2], got == NULL ? 0U : got->xltype, got == NULL ? 0.0 : got->val.num, oracle, a[0], a[1], a[2], a[3], a[4]);
        return 1;
    }
    return 0;
}
static int halo_replay(HMODULE dll)
{
    FILE *file = fopen("tests/data/halo.tsv", "r");
    if (file == NULL) { return 1; }
    char line[1024];
    unsigned count = 0;
    int bad = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
        char *context = NULL;
        char *f[10];
        size_t n = 0;
        for (char *s = strtok_s(line, "\t\r\n", &context); s != NULL && n < 10; s = strtok_s(NULL, "\t\r\n", &context)) { f[n++] = s; }
        if (n != 10) { bad = 1; break; }
        if (strcmp(f[1], "f64") != 0) { continue; }
        bad |= halo_reference_row(dll, f, &count);
    }
    bad |= ferror(file) || count < 100;
    (void)fclose(file);
    printf("XLL halo: %u reference rows, %d failures\n", count, bad);
    return bad;
}
static int halo_is_error(const XLOPER12 *r, int err) { return r != NULL && r->xltype == xltypeErr && r->val.err == err; }
static int halo_close(double a, double b) { return fabs(a - b) <= 1e-12 * fabs(b); }
static int halo_others(HMODULE dll)
{
    int bad = 0;
    const double cells_v[9] = {70, 0.3, 0.7, 0, 0, 0, -1, 0, 0};
    XLOPER12 cells[9];
    for (size_t j = 0; j < 9; ++j) { cells[j] = (XLOPER12){.val.num = cells_v[j], .xltype = xltypeNum}; }
    // cppcheck-suppress unreadVariable
    XLOPER12 range = {.val.array = {cells, 1, 9}, .xltype = xltypeMulti};
    const rm_cosmo_params p = {70, 0.3, 0.7, 0, 0, -1, 0, 0, 0};
    FARPROC fn[HCOUNT];
    for (size_t i = 0; i < HCOUNT; ++i) { fn[i] = GetProcAddress(dll, hrows[i].symbol); bad |= fn[i] == NULL; }
    if (bad != 0) { return 1; }
    double want = 0;
    const XLOPER12 *got = NULL;
    /* Bit-for-bit with the C library. */
    bad |= rm_cosmo_proper_kpc_per_arcsec(&p, 1.5, &want, NULL) != 0;
    { const double v[] = {1.5}; got = call_h(fn[halo_index("proper_kpc_per_arcsec")], HS_CZ, &range, v); }
    bad |= got->xltype != xltypeNum || got->val.num != want;
    bad |= rm_cosmo_lookback_time_between(&p, 0.5, 2, &want, NULL) != 0;
    { const double v[] = {0.5, 2}; got = call_h(fn[halo_index("lookback_time_between")], HS_CZZ, &range, v); }
    bad |= got->xltype != xltypeNum || got->val.num != want;
    bad |= rm_cosmo_survey_comoving_volume(&p, 0.5, 1, 100, &want, NULL) != 0;
    { const double v[] = {0.5, 1, 100}; got = call_h(fn[halo_index("survey_comoving_volume")], HS_C3, &range, v); }
    bad |= got->xltype != xltypeNum || got->val.num != want;
    bad |= rm_cosmo_band_luminosity_erg_s(&p, 1, 1e-13, 1.9, &want, NULL) != 0;
    { const double v[] = {1, 1e-13, 1.9}; got = call_h(fn[halo_index("band_luminosity_erg_s")], HS_C3, &range, v); }
    bad |= got->xltype != xltypeNum || got->val.num != want;
    /* Identities: the scale is the arcminute scale over 60; luminosity and flux are inverse. */
    { const double v[] = {1.5}; got = call_h(fn[halo_index("proper_kpc_per_arcsec")], HS_CZ, &range, v); }
    bad |= got->xltype != xltypeNum || !halo_close(got->val.num * 60, 0 + (rm_cosmo_proper_kpc_per_arcmin(&p, 1.5, &want, NULL) == 0 ? want : -1));
    double luminosity = 0;
    { const double v[] = {1, 1e-13}; got = call_h(fn[halo_index("luminosity_erg_s")], HS_CZZ, &range, v); }
    bad |= got->xltype != xltypeNum;
    if (got->xltype == xltypeNum) { luminosity = got->val.num; }
    { const double v[] = {1, luminosity}; got = call_h(fn[halo_index("flux_erg_s_cm2")], HS_CZZ, &range, v); }
    bad |= got->xltype != xltypeNum || !halo_close(got->val.num, 1e-13);
    return bad;
}
static int halo_sets(HMODULE dll)
{
    int bad = 0;
    const XLOPER12 *got = NULL;
    FARPROC set_fn = GetProcAddress(dll, hrows[halo_index("cosmology_set")].symbol);
    if (set_fn == NULL) { return 1; }
    /* The named set: the values of docs/excel.md for the first Planck 2018 set; a missing value is #NUM!. */
    XCHAR storage[64];
    XLOPER12 key = halo_text("planck2018_ttteee_lowe_lensing", storage);
    got = call_h(set_fn, HS_K1, &key, NULL);
    bad |= got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != 11;
    if (bad == 0) {
        const double doc[] = {67.36, 0.3153, 0.6847, 0.02237, 0.12, 0.9649, 0.8111, 2.7255, 3.046, 0.06, 0.0493016923285};
        for (size_t j = 0; j < 11; ++j) {
            const XLOPER12 *cell = &got->val.array.lparray[j];
            bad |= cell->xltype != xltypeNum || fabs(cell->val.num - doc[j]) > 1e-9 * fabs(doc[j]);
        }
    }
    XLOPER12 wmap = halo_text("wmap9_ecmb_bao_h0", storage);
    got = call_h(set_fn, HS_K1, &wmap, NULL);
    if (got->xltype == xltypeMulti && got->val.array.columns == 11) {
        int errors = 0;
        for (size_t j = 0; j < 11; ++j) { errors += got->val.array.lparray[j].xltype == xltypeErr ? 1 : 0; }
        bad |= errors == 0;
    } else { bad = 1; }
    return bad;
}
/* One invalid input for each function. */
static int halo_invalid_keyed(FARPROC address, int shape, const char *symbol)
{
    int bad = 0;
    const double good[4] = {1, 1, 1, 1};
    const double nan4[4] = {NAN, 1, 1, 1};
    XCHAR storage[64];
    XCHAR storage2[64];
    XLOPER12 unknown = halo_text("no_such_name", storage2);
    XLOPER12 number = {.val.num = 1, .xltype = xltypeNum};
    if (shape == HS_K2) {
        const int multiplicity = strstr(symbol, "multiplicity") != NULL;
        XLOPER12 key = halo_text(multiplicity ? "tinker2008_table2_delta200" : "duffy2008_200c_full_z0_2", storage);
        bad |= !halo_is_error(call_h(address, HS_K2, &key, nan4), xlerrNum);
        bad |= !halo_is_error(call_h(address, HS_K2, &unknown, good), xlerrNum);
        bad |= !halo_is_error(call_h(address, HS_K2, &number, good), xlerrValue);
        return bad;
    }
    bad |= !halo_is_error(call_h(address, HS_K1, &unknown, good), xlerrNum);
    bad |= !halo_is_error(call_h(address, HS_K1, &number, good), xlerrValue);
    return bad;
}
static int halo_invalid(HMODULE dll)
{
    int bad = 0;
    const double cells_v[9] = {70, 0.3, 0.7, 0, 0, 0, -1, 0, 0};
    XLOPER12 cells[9];
    for (size_t j = 0; j < 9; ++j) { cells[j] = (XLOPER12){.val.num = cells_v[j], .xltype = xltypeNum}; }
    // cppcheck-suppress unreadVariable
    XLOPER12 range = {.val.array = {cells, 1, 9}, .xltype = xltypeMulti};
    XCHAR storage[64];
    XLOPER12 known = halo_text("duffy2008_200c_full_z0_2", storage);
    XCHAR storage2[64];
    XLOPER12 unknown = halo_text("no_such_name", storage2);
    XLOPER12 number = {.val.num = 1, .xltype = xltypeNum};
    int reported = 0;
    for (size_t i = 0; i < HCOUNT; ++i) {
        if (i > 0 && bad != 0 && reported == 0) { fprintf(stderr, "XLL halo invalid input: %s\n", hrows[i - 1].symbol); reported = 1; }
        FARPROC address = GetProcAddress(dll, hrows[i].symbol);
        if (address == NULL) { bad = 1; continue; }
        const double good[4] = {1, 1, 1, 1};
        const double nan4[4] = {NAN, 1, 1, 1};
        double negative[4] = {-1, 1, 1, 1};
        XLOPER12 *first = NULL;
        switch (hrows[i].shape) {
        case HS_CZ: case HS_CZZ: case HS_C3: first = &range; break;
        case HS_K2: first = strstr(hrows[i].symbol, "multiplicity") != NULL ? NULL : &known; break;
        case HS_K1: case HS_N3: case HS_N4: break;
        }
        if (hrows[i].shape == HS_K2 || hrows[i].shape == HS_K1) {
            bad |= halo_invalid_keyed(address, hrows[i].shape, hrows[i].symbol);
            continue;
        }
        bad |= !halo_is_error(call_h(address, hrows[i].shape, first, nan4), xlerrNum);
        negative[0] = -1;
        bad |= call_h(address, hrows[i].shape, first, negative)->xltype != xltypeErr;
        if (first != NULL) {
            // cppcheck-suppress redundantAssignment
            cells[5].val.num = 0.5;
            bad |= !halo_is_error(call_h(address, hrows[i].shape, first, good), xlerrNum);
            // cppcheck-suppress redundantAssignment
            cells[5].val.num = 0;
            bad |= call_h(address, hrows[i].shape, &number, good)->xltype != xltypeErr;
        }
    }
    if (bad != 0 && reported == 0) { fprintf(stderr, "XLL halo invalid input: %s\n", hrows[HCOUNT - 1].symbol); }
    return bad;
}
static int check_halo(HMODULE dll)
{
    int bad = 0;
    for (size_t i = 0; i < HCOUNT; ++i) {
        bad |= seen_h[i] != 1;
        if (halo_doc_seen[i] != 1) { fprintf(stderr, "XLL docs: %ls must appear once in the sets and halos table\n", hrows[i].name); bad = 1; }
    }
    bad |= halo_replay(dll);
    const int others = halo_others(dll);
    const int invalid = halo_invalid(dll);
    if (others != 0 || invalid != 0) { fprintf(stderr, "XLL halo: identities %d, invalid inputs %d\n", others, invalid); }
    bad |= others | invalid;
    printf("XLL halo: %u functions, %d failures\n", (unsigned)HCOUNT, bad);
    return bad;
}
#endif
