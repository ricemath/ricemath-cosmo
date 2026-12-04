/* Included by harness.c: check the guide against registered IDs and live exports. */
static int docs_example(HMODULE dll, char output[4][256])
{
    double values[] = {70, 0.3, 0.7, 0, 0, 0, -1, 0, 1};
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
static int check_docs(HMODULE dll)
{
    char output[4][256];
    if (docs_example(dll, output) != 0) { return 1; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "XLL docs: missing docs/excel-xll.md\n"); return 1; }
    unsigned covered[sizeof rows / sizeof rows[0]] = {0};
    char line[2048];
    unsigned line_number = 0;
    size_t example_line = 0;
    int state = 0;
    int bad = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        ++line_number;
        line[strcspn(line, "\r\n")] = '\0';
        if (state == 1 || state == 2) {
            const char *expected = state == 1 ? "```text" : example_line < 4 ? output[example_line] : "```";
            if (strcmp(line, expected) != 0) {
                bad = docs_difference(line_number, expected, line); break;
            }
            if (state == 1) { state = 2; }
            else if (++example_line == 5) { state = 3; }
        } else if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            if (state != 0) { bad = docs_difference(line_number, "one example marker", line); break; }
            state = 1;
        } else if (strncmp(line, "| `COSMO.", 9) == 0) {
            size_t i = 0;
            for (; i < sizeof rows / sizeof rows[0]; ++i) {
                char prefix[256];
                (void)snprintf(prefix, sizeof prefix, "| `%ls` |", rows[i].name);
                if (strncmp(line, prefix, strlen(prefix)) == 0) { ++covered[i]; break; }
            }
            if (i == sizeof rows / sizeof rows[0]) {
                bad = docs_difference(line_number, "a registered Excel ID", line); break;
            }
        }
    }
    if (ferror(file)) { bad = 1; }
    (void)fclose(file);
    if (bad != 0) { return 1; }
    if (state != 3) { return docs_difference(line_number + 1, "complete marked example block", "end of document"); }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (covered[i] != 1) {
            fprintf(stderr, "XLL docs: %ls must appear once in the function table (found %u)\n", rows[i].name, covered[i]);
            return 1;
        }
    }
    puts("XLL docs: function table and example match");
    return 0;
}
