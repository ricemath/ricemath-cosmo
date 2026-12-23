/* Independent reference replay for the three model-based structure UDFs. */
#ifndef RICEMATH_XLL_TEST_STRUCTURE_H
#define RICEMATH_XLL_TEST_STRUCTURE_H
#include <math.h>
static int structure_row(HMODULE dll, const char *name, const double *v)
{
    const int power = strcmp(name, "power") == 0;
    const char *symbol = "xll_amplitude_from_sigma8";
    if (power != 0) { symbol = "xll_power_spectrum_eh98"; }
    else if (strcmp(name, "sigma8") == 0) { symbol = "xll_sigma8_from_amplitude"; }
    FARPROC address = GetProcAddress(dll, symbol);
    if (address == NULL) { return 1; }
    const double model_values[] = {100 * v[2], v[0], 0, 0, 0, 0, 0, 0, 0};
    XLOPER12 cells[9];
    for (size_t j = 0; j < 9; ++j) {
        cells[j] = (XLOPER12){.val.num = model_values[j], .xltype = xltypeNum};
    }
    XLOPER12 range = {.val.array = {cells, 1, 9}, .xltype = xltypeMulti};
    double args[6] = {v[4], v[5], v[1], v[3], 0, 0};
    if (power != 0) {
        const double power_args[] = {v[5], v[6], v[4], 25000, v[1], v[3]};
        memcpy(args, power_args, sizeof args);
    }
    const enum Shape shape = power != 0 ? C6 : C4;
    const XLOPER12 *got = invoke_structure(address, shape, &range, args);
    if (got->xltype != xltypeNum || fabs(got->val.num - v[7]) > v[8] * fabs(v[7])) { return 1; }
    args[0] = NAN;
    got = invoke_structure(address, shape, &range, args);
    return got->xltype != xltypeErr || got->val.err != xlerrNum;
}
static int structure_values(char **context, double v[9])
{
    for (size_t j = 0; j < 9; ++j) {
        const char *token = strtok_s(NULL, "\t", context);
        if (token == NULL) { return 0; }
        char *end = NULL;
        errno = 0;
        v[j] = strtod(token, &end);
        if (errno != 0 || end == token || end[strspn(end, "\r\n")] != '\0') { return 0; }
    }
    return strtok_s(NULL, "\t", context) == NULL;
}
static int check_structure(HMODULE dll)
{
    FILE *file = fopen("tests/data/power_spectrum.tsv", "r");
    if (file == NULL) { return 1; }
    char line[2048];
    unsigned count = 0;
    int bad = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
        char *context = NULL;
        const char *name = strtok_s(line, "\t", &context);
        double v[9];
        if (name == NULL || !structure_values(&context, v)) { bad = 1; break; }
        if (strcmp(name, "power") != 0 && strcmp(name, "sigma8") != 0 && strcmp(name, "amplitude") != 0) {
            bad = 1; break;
        }
        bad |= structure_row(dll, name, v);
        ++count;
    }
    bad |= ferror(file) || count != 16;
    (void)fclose(file);
    printf("XLL structure: %u reference rows and invalid inputs, %d failures\n", count, bad);
    return bad;
}
#endif
