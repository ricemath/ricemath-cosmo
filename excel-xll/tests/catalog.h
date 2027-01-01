/* Catalogue replay checks compare every returned row with the C library. */
#ifndef RICEMATH_XLL_TEST_CATALOG_H
#define RICEMATH_XLL_TEST_CATALOG_H
static const char *const catalog_symbols[] = {
    "set_count", "set_key", "set_params", "settings_info_count", "settings_info", "version"
};
static const XCHAR *const catalog_ids[] = {
    L"COSMO.SET_COUNT", L"COSMO.SET_KEY", L"COSMO.SET_PARAMS",
    L"COSMO.SETTINGS_INFO_COUNT", L"COSMO.SETTINGS_INFO", L"COSMO.VERSION"
};
static const XCHAR *const catalog_types[] = {L"Q$", L"QB$", L"QQB$", L"Q$", L"QB$", L"Q$"};
static unsigned catalog_seen[6];
static unsigned catalog_doc_seen[6];
static int catalog_doc_row(const char *line)
{
    for (size_t i = 0; i < 6; ++i) {
        char prefix[128];
        (void)snprintf(prefix, sizeof prefix, "| `%ls` |", catalog_ids[i]);
        if (strncmp(line, prefix, strlen(prefix)) == 0) { ++catalog_doc_seen[i]; return 1; }
    }
    return 0;
}
static int catalog_record(XLOPER12 **args)
{
    for (size_t i = 0; i < 6; ++i) {
        if (equal_text(args[3], catalog_ids[i])) {
            XCHAR proc[64];
            (void)swprintf(proc, 64, L"xll_%hs", catalog_symbols[i]);
            ++catalog_seen[i];
            if (!equal_text(args[1], proc) || !equal_text(args[2], catalog_types[i])) { ++failures; }
            return 1;
        }
    }
    return 0;
}
static const XLOPER12 *catalog_call(HMODULE dll, size_t i, XLOPER12 *key, double number)
{
    char symbol[64];
    (void)snprintf(symbol, sizeof symbol, "xll_%s", catalog_symbols[i]);
    FARPROC address = GetProcAddress(dll, symbol);
    typedef XLOPER12 *(WINAPI *F0)(void);
    typedef XLOPER12 *(WINAPI *F1)(double);
    typedef XLOPER12 *(WINAPI *F2)(XLOPER12 *, double);
    F0 f0 = NULL; F1 f1 = NULL; F2 f2 = NULL;
    if (address == NULL) { return NULL; }
    if (i == 1 || i == 4) {
        memcpy((void *)&f1, (const void *)&address, sizeof f1);
        return f1(number);
    }
    if (i == 2) {
        memcpy((void *)&f2, (const void *)&address, sizeof f2);
        return f2(key, number);
    }
    memcpy((void *)&f0, (const void *)&address, sizeof f0);
    return f0();
}
static int catalog_number(const XLOPER12 *r, double want)
{
    return r != NULL && r->xltype == xltypeNum && r->val.num == want;
}
static int catalog_text(const XLOPER12 *r, const char *want)
{
    XCHAR storage[256];
    const size_t n = strlen(want);
    if (n > 255) { return 0; }
    for (size_t i = 0; i < n; ++i) { storage[i] = (XCHAR)(unsigned char)want[i]; }
    storage[n] = 0;
    return r != NULL && equal_text(r, storage);
}
static int catalog_params(HMODULE dll, const char *name, int radiation)
{
    XCHAR storage[64];
    XLOPER12 key = halo_text(name, storage);
    rm_cosmo_params p;
    if (rm_cosmo_set_params(name, radiation, &p, NULL) != 0) { return 1; }
    const double want[] = {p.h0, p.om0, p.ode0, p.t_cmb0, p.n_eff, (double)p.dark_energy, p.w0, p.wa, (double)p.kind};
    const XLOPER12 *r = catalog_call(dll, 2, &key, (double)radiation);
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 1 || r->val.array.columns != 9) { return 1; }
    for (size_t i = 0; i < 9; ++i) {
        if (!catalog_number(&r->val.array.lparray[i], want[i])) { return 1; }
    }
    /* A set result must also be accepted directly as a cosmology range. */
    FARPROC distance = GetProcAddress(dll, "xll_comoving_distance");
    if (distance == NULL) { return 1; }
    XLOPER12 range = *r;
    double expected = 0;
    if (rm_cosmo_comoving_distance(&p, 1, &expected, NULL) != 0) { return 1; }
    return !catalog_number(invoke(distance, CZ, &range, 1, 0), expected);
}
static int catalog_info(HMODULE dll, size_t index)
{
    rm_cosmo_key_info info;
    if (rm_cosmo_settings_info(index, &info, NULL) != 0) { return 1; }
    const XLOPER12 *r = catalog_call(dll, 4, NULL, (double)index);
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 1 || r->val.array.columns != 11) { return 1; }
    const XLOPER12 *c = r->val.array.lparray;
    const char *strings[] = {info.key, info.unit, info.default_name, info.citation, info.locator, info.text};
    for (size_t i = 0; i < 6; ++i) { if (!catalog_text(&c[i], strings[i])) { return 1; } }
    const double numbers[] = {(double)info.has_default, info.default_value, info.min, info.max, (double)info.min_open};
    for (size_t i = 0; i < 5; ++i) {
        if (fabs(numbers[i]) <= DBL_MAX) {
            if (!catalog_number(&c[6 + i], numbers[i])) { return 1; }
        } else if (!halo_is_error(&c[6 + i], xlerrNum)) { return 1; }
    }
    return 0;
}
static int check_catalog(HMODULE dll)
{
    int bad = 0;
    for (size_t i = 0; i < 6; ++i) { bad |= catalog_seen[i] != 1 || catalog_doc_seen[i] != 1; }
    bad |= !catalog_number(catalog_call(dll, 0, NULL, 0), (double)rm_cosmo_set_count());
    bad |= !catalog_number(catalog_call(dll, 3, NULL, 0), (double)rm_cosmo_settings_info_count());
    bad |= !catalog_text(catalog_call(dll, 5, NULL, 0), rm_cosmo_version());
    for (size_t i = 0; i < rm_cosmo_set_count(); ++i) {
        char key[64];
        if (rm_cosmo_set_key(i, key, sizeof key) != 0) { return 1; }
        bad |= !catalog_text(catalog_call(dll, 1, NULL, (double)i), key);
        bad |= catalog_params(dll, key, 0) | catalog_params(dll, key, 1);
    }
    for (size_t i = 0; i < rm_cosmo_settings_info_count(); ++i) { bad |= catalog_info(dll, i); }
    const double invalid[] = {-1, 0.5, NAN, INFINITY, 1e100};
    for (size_t j = 0; j < sizeof invalid / sizeof invalid[0]; ++j) {
        bad |= !halo_is_error(catalog_call(dll, 1, NULL, invalid[j]), xlerrNum);
        bad |= !halo_is_error(catalog_call(dll, 4, NULL, invalid[j]), xlerrNum);
    }
    bad |= !halo_is_error(catalog_call(dll, 1, NULL, (double)rm_cosmo_set_count()), xlerrNum);
    bad |= !halo_is_error(catalog_call(dll, 4, NULL, (double)rm_cosmo_settings_info_count()), xlerrNum);
    XCHAR storage[64];
    XLOPER12 key = halo_text("no_such_set", storage);
    bad |= !halo_is_error(catalog_call(dll, 2, &key, 0), xlerrNum);
    key = (XLOPER12){.val.num = 1, .xltype = xltypeNum};
    bad |= !halo_is_error(catalog_call(dll, 2, &key, 0), xlerrValue);
    char first[64];
    if (rm_cosmo_set_key(0, first, sizeof first) != 0) { return 1; }
    key = halo_text(first, storage);
    bad |= !halo_is_error(catalog_call(dll, 2, &key, 2), xlerrNum);
    bad |= !halo_is_error(catalog_call(dll, 2, &key, NAN), xlerrNum);
    printf("XLL catalogue: all sets, metadata, version and edge cases: %d failures\n", bad);
    return bad;
}
#endif
