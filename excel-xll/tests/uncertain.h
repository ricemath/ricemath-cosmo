/* Part of the harness translation unit: check the _U functions against the reference table. */
#ifndef RICEMATH_XLL_TEST_UNCERTAIN_H
#define RICEMATH_XLL_TEST_UNCERTAIN_H
#include <math.h>
typedef XLOPER12 *(WINAPI *UFnCZ)(XLOPER12 *, double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *UFnB2)(double, double, double, double);
typedef XLOPER12 *(WINAPI *PlainCZ)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *PlainB2)(double, double);
static int u_close(double got, double want)
{
    return fabs(got - want) <= 1e-9 * fabs(want) + 1e-300 || fabs(got - want) < 1e-12 * fabs(got);
}
static int u_is_row(const XLOPER12 *r)
{
    return r != NULL && r->xltype == xltypeMulti && r->val.array.rows == 1 && r->val.array.columns == 3 &&
           r->val.array.lparray[0].xltype == xltypeNum && r->val.array.lparray[1].xltype == xltypeNum &&
           r->val.array.lparray[2].xltype == xltypeStr;
}
static int u_bits_equal(double a, double b)
{
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}
static int u_model_code(const char *kind)
{
    if (strcmp(kind, "lambda") == 0) { return 0; }
    return strcmp(kind, "constant") == 0 ? 1 : 2;
}
static int u_take(const XLOPER12 *r, double *got)
{
    if (!u_is_row(r)) { return 0; }
    got[0] = r->val.array.lparray[0].val.num;
    got[1] = r->val.array.lparray[1].val.num;
    return 1;
}
static int u_call_pair(FARPROC u_address, FARPROC p_address, const double *v, const double *s, double *plain, double *got)
{
    UFnB2 u = NULL;
    PlainB2 p = NULL;
    memcpy((void *)&u, (const void *)&u_address, sizeof u);
    memcpy((void *)&p, (const void *)&p_address, sizeof p);
    *plain = p(v[0], v[1])->val.num;
    return u_take(u(v[0], v[1], s[0], s[1]), got);
}
static int u_call_model(FARPROC u_address, FARPROC p_address, char *const *fields, const double *v, const double *s,
                        double *plain, double *got)
{
    const double curved = strcmp(fields[0], "1") == 0 ? 0 : 1;
    const double model[9] = {v[0], v[1], v[2], v[3], v[4], (double)u_model_code(fields[1]), v[5], v[6], curved};
    const double model_sd[9] = {s[0], s[1], s[2], s[3], s[4], 0, s[5], s[6], 0};
    XLOPER12 cells[9];
    XLOPER12 sd_cells[9];
    for (size_t j = 0; j < 9; ++j) {
        cells[j] = (XLOPER12){.val.num = model[j], .xltype = xltypeNum};
        sd_cells[j] = (XLOPER12){.val.num = model_sd[j], .xltype = xltypeNum};
    }
    XLOPER12 range = {.val.array = {cells, 3, 3}, .xltype = xltypeMulti};
    XLOPER12 sd_range = {.val.array = {sd_cells, 3, 3}, .xltype = xltypeMulti};
    UFnCZ u = NULL;
    PlainCZ p = NULL;
    memcpy((void *)&u, (const void *)&u_address, sizeof u);
    memcpy((void *)&p, (const void *)&p_address, sizeof p);
    *plain = p(&range, v[7])->val.num;
    return u_take(u(&range, v[7], &sd_range, s[7]), got);
}
static int u_reference_row(HMODULE dll, char *line)
{
    char *context = NULL;
    char *fields[28];
    size_t n = 0;
    for (char *s = strtok_s(line, "\t\r\n", &context); s != NULL && n < 28; s = strtok_s(NULL, "\t\r\n", &context)) { fields[n++] = s; }
    if (n != 28) { return 1; }
    double num[25];
    for (size_t j = 0; j < 25; ++j) { num[j] = strtod(fields[3 + j], NULL); }
    const double *v = num;
    const double *s = num + 8;
    const double expected = num[24];
    const char *fn = fields[2];
    const int pair = strcmp(fn, "drag_redshift_eh98") == 0 || strcmp(fn, "recombination_redshift_hs96") == 0;
    if (strcmp(fn, "drag_redshift_eh98") == 0 && v[3] == 0 && v[4] == 0) { return 0; }
    char name[160];
    (void)snprintf(name, sizeof name, "xll_%s_u", fn);
    FARPROC u_address = GetProcAddress(dll, name);
    (void)snprintf(name, sizeof name, "xll_%s", fn);
    FARPROC p_address = GetProcAddress(dll, name);
    if (u_address == NULL || p_address == NULL) { return 1; }
    double plain = 0;
    double got[2] = {0, 0};
    const int row = pair ? u_call_pair(u_address, p_address, v, s, &plain, got) : u_call_model(u_address, p_address, fields, v, s, &plain, got);
    if (!row) { fprintf(stderr, "U %s: not a row\n", fn); return 1; }
    if (!u_bits_equal(got[0], plain) || !u_close(got[1], expected)) {
        fprintf(stderr, "U difference: %s %s %.17g (plain %.17g) sd %.17g want %.17g\n", fn, fields[1], got[0], plain, got[1], expected);
        return 1;
    }
    return 0;
}
static int check_uncertain(HMODULE dll)
{
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { return 1; }
    char line[4096];
    unsigned count = 0;
    int bad = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        bad |= u_reference_row(dll, line);
        ++count;
    }
    bad |= ferror(file) || count < 60;
    (void)fclose(file);
    /* Edge cases on omega_matter_u. */
    FARPROC address = GetProcAddress(dll, "xll_omega_matter_u");
    UFnCZ u = NULL;
    memcpy((void *)&u, (const void *)&address, sizeof u);
    const double model[9] = {70, 0.3, 0.7, 0, 0, 0, -1, 0, 0};
    XLOPER12 cells[9];
    XLOPER12 nil[9];
    for (size_t j = 0; j < 9; ++j) {
        cells[j] = (XLOPER12){.val.num = model[j], .xltype = xltypeNum};
        nil[j] = (XLOPER12){.xltype = xltypeNil};
    }
    XLOPER12 range = {.val.array = {cells, 3, 3}, .xltype = xltypeMulti};
    XLOPER12 nil_range = {.val.array = {nil, 3, 3}, .xltype = xltypeMulti};
    const XLOPER12 *got = u(&range, 1, &nil_range, 0);
    bad |= !u_is_row(got) || got->val.array.lparray[1].val.num != 0 || got->val.array.lparray[2].val.str[0] != 0;
    got = u(&range, 0.05, &nil_range, 0.1);
    bad |= !u_is_row(got) || got->val.array.lparray[2].val.str[0] < 12 || got->val.array.lparray[2].val.str[1] != L'n' ||
           got->val.array.lparray[2].val.str[got->val.array.lparray[2].val.str[0]] != L'z';
    got = u(&range, 1, &nil_range, -1);
    bad |= got->xltype != xltypeErr || got->val.err != xlerrNum;
    got = u(&range, -1, &nil_range, 0.1);
    bad |= got->xltype != xltypeErr;
    printf("XLL uncertain: %u reference rows and edge cases, %d failures\n", count, bad);
    return bad;
}
#endif
