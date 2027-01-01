/* Cell-valued catalogue functions. No settings object or address is stored in a cell. */
#ifndef RICEMATH_XLL_CATALOG_H
#define RICEMATH_XLL_CATALOG_H
#include <float.h>
__declspec(dllexport) XLOPER12 *WINAPI xll_set_count(void);
__declspec(dllexport) XLOPER12 *WINAPI xll_set_key(double index);
__declspec(dllexport) XLOPER12 *WINAPI xll_set_params(const XLOPER12 *key, double radiation);
__declspec(dllexport) XLOPER12 *WINAPI xll_settings_info_count(void);
__declspec(dllexport) XLOPER12 *WINAPI xll_settings_info(double index);
__declspec(dllexport) XLOPER12 *WINAPI xll_version(void);
static int catalog_index(double index, size_t count, size_t *out)
{
    if (!(index >= 0 && index < (double)count && floor(index) == index)) { return 0; }
    *out = (size_t)index;
    return 1;
}
static XLOPER12 *catalog_string(const char *value)
{
    static _Thread_local XCHAR storage[256];
    result = text(value, storage);
    return &result;
}
XLOPER12 *WINAPI xll_set_count(void) { return finish(0, (double)rm_cosmo_set_count()); }
XLOPER12 *WINAPI xll_settings_info_count(void) { return finish(0, (double)rm_cosmo_settings_info_count()); }
XLOPER12 *WINAPI xll_version(void) { return catalog_string(rm_cosmo_version()); }
XLOPER12 *WINAPI xll_set_key(double index)
{
    size_t i = 0;
    if (!catalog_index(index, rm_cosmo_set_count(), &i)) { return error_result(xlerrNum); }
    char key[256];
    const int32_t status = rm_cosmo_set_key(i, key, sizeof key);
    if (status != 0) { return finish(status, 0); }
    return catalog_string(key);
}
XLOPER12 *WINAPI xll_set_params(const XLOPER12 *key, double radiation)
{
    char name[64];
    const int error = key_text(key, name);
    if (error != 0) { return error_result(error); }
    if (radiation != 0 && radiation != 1) { return error_result(xlerrNum); }
    rm_cosmo_params p;
    const int32_t status = rm_cosmo_set_params(name, (int32_t)radiation, &p, NULL);
    if (status != 0) { return finish(status, 0); }
    const double values[] = {p.h0, p.om0, p.ode0, p.t_cmb0, p.n_eff, (double)p.dark_energy, p.w0, p.wa, (double)p.kind};
    static _Thread_local XLOPER12 cells[9];
    for (size_t j = 0; j < 9; ++j) { cells[j] = (XLOPER12){.val.num = values[j], .xltype = xltypeNum}; }
    result = (XLOPER12){.val.array = {cells, 1, 9}, .xltype = xltypeMulti};
    return &result;
}
XLOPER12 *WINAPI xll_settings_info(double index)
{
    size_t i = 0;
    if (!catalog_index(index, rm_cosmo_settings_info_count(), &i)) { return error_result(xlerrNum); }
    rm_cosmo_key_info info;
    const int32_t status = rm_cosmo_settings_info(i, &info, NULL);
    if (status != 0) { return finish(status, 0); }
    const char *strings[] = {info.key, info.unit, info.default_name, info.citation, info.locator, info.text};
    const double numbers[] = {(double)info.has_default, info.default_value, info.min, info.max, (double)info.min_open};
    static _Thread_local XCHAR storage[6][256];
    static _Thread_local XLOPER12 cells[11];
    for (size_t j = 0; j < 6; ++j) { cells[j] = text(strings[j], storage[j]); }
    for (size_t j = 0; j < 5; ++j) {
        cells[j + 6] = (fabs(numbers[j]) <= DBL_MAX) ? (XLOPER12){.val.num = numbers[j], .xltype = xltypeNum}
            : (XLOPER12){.val.err = xlerrNum, .xltype = xltypeErr};
    }
    result = (XLOPER12){.val.array = {cells, 1, 11}, .xltype = xltypeMulti};
    return &result;
}
static const struct { const char *proc, *id, *types, *labels, *help; } catalog_rows[] = {
    {"xll_set_count", "COSMO.SET_COUNT", "Q$", "", "Number of named cosmology sets."},
    {"xll_set_key", "COSMO.SET_KEY", "QB$", "index", "Set key at a zero-based integer index."},
    {"xll_set_params", "COSMO.SET_PARAMS", "QQB$", "key,use_radiation", "Model range from a named set; use_radiation is 0 or 1."},
    {"xll_settings_info_count", "COSMO.SETTINGS_INFO_COUNT", "Q$", "", "Number of settings metadata rows; requires no settings object."},
    {"xll_settings_info", "COSMO.SETTINGS_INFO", "QB$", "index", "Settings metadata at a zero-based integer index, in eleven cells."},
    {"xll_version", "COSMO.VERSION", "Q$", "", "Version text of the C library."}
};
static int register_catalog(XLOPER12 *module)
{
    for (size_t i = 0; i < sizeof catalog_rows / sizeof catalog_rows[0]; ++i) {
        const char *strings[] = {catalog_rows[i].proc, catalog_rows[i].types, catalog_rows[i].id,
            catalog_rows[i].labels, "ricemath cosmo", "", "", catalog_rows[i].help,
            "Zero-based integer index, or the name of a cosmology set.", "Radiation: 0 off, 1 on."};
        XCHAR storage[10][256];
        XLOPER12 values[10];
        for (size_t j = 0; j < 10; ++j) { values[j] = text(strings[j], storage[j]); }
        XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum};
        XLOPER12 *args[] = {module, &values[0], &values[1], &values[2], &values[3], &macro,
            &values[4], &values[5], &values[6], &values[7], &values[8], &values[9]};
        XLOPER12 registered = {0};
        if (excel(xlfRegister, 12, args, &registered) != xlretSuccess || registered.xltype != xltypeNum) { return 0; }
    }
    return 1;
}
#endif
