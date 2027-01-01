#include "xll_abi.h"
#include "ricemath_cosmo.h"
#include <math.h>
#include <stdio.h>
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <string.h>
#include <stdint.h>

static Excel12vFn excel;
static _Thread_local XLOPER12 result;
static XLOPER12 *error_result(int error)
{
    result = (XLOPER12){.val.err = error, .xltype = xltypeErr};
    return &result;
}
static XLOPER12 text(const char *s, XCHAR storage[256])
{
    size_t n = strlen(s);
    if (n > 255) { n = 255; }
    for (size_t i = 0; i < n; ++i) { storage[i + 1] = (XCHAR)(unsigned char)s[i]; }
    storage[0] = (XCHAR)n;
    return (XLOPER12){.val.str = storage, .xltype = xltypeStr};
}
static int read_cells(const XLOPER12 *multi, double v[9])
{
    if ((multi->xltype & 0xfffU) != xltypeMulti || multi->val.array.lparray == NULL ||
        multi->val.array.rows <= 0 || multi->val.array.columns <= 0) { return xlerrNum; }
    const int64_t n = (int64_t)multi->val.array.rows * multi->val.array.columns;
    if (n < 3 || n > 9) { return xlerrNum; }
    for (size_t i = 0; i < (size_t)n; ++i) {
        const XLOPER12 *cell = &multi->val.array.lparray[i];
        if (i >= 3 && (cell->xltype == xltypeMissing || cell->xltype == xltypeNil)) { continue; }
        if (cell->xltype != xltypeNum) { return xlerrValue; }
        v[i] = cell->val.num;
    }
    return 0;
}
static int model_full(XLOPER12 *input, rm_cosmo_params *params, double v[9])
{
    XLOPER12 multi = {0};
    XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (excel == NULL || input == NULL || excel(xlCoerce, 2, args, &multi) != xlretSuccess) { return xlerrValue; }
    const double start[9] = {0, 0, 0, 0, 0, 0, -1, 0, 1};
    memcpy(v, start, sizeof start);
    const int error = read_cells(&multi, v);
    XLOPER12 *release[] = {&multi};
    (void)excel(xlFree, 1, release, NULL);
    if (error != 0) { return error; }
    if (!(v[5] == 0 || v[5] == 1 || v[5] == 2) || !(v[8] == 0 || v[8] == 1)) { return xlerrNum; }
    *params = (rm_cosmo_params){v[0], v[1], v[2], v[3], v[4], v[6], v[7], (int32_t)v[8], (int32_t)v[5]};
    return 0;
}
static int model(XLOPER12 *input, rm_cosmo_params *params)
{
    double v[9];
    return model_full(input, params, v);
}
static XLOPER12 *finish(int32_t status, double value)
{
    if (status != 0) {
        const int kind = rm_cosmo_error_kind(status);
        return error_result(kind == RM_COSMO_INVALID_INPUT || kind == RM_COSMO_NO_VALUE ? xlerrNum : xlerrValue);
    }
    result = (XLOPER12){.val.num = value, .xltype = xltypeNum};
    return &result;
}
#define CORE_C const rm_cosmo_params *, double *, rm_cosmo_error_detail *
#define CORE_CZ const rm_cosmo_params *, double, double *, rm_cosmo_error_detail *
#define CORE_CZZ const rm_cosmo_params *, double, double, double *, rm_cosmo_error_detail *
#define CORE_C4 const rm_cosmo_params *, double, double, double, double, double *, rm_cosmo_error_detail *
#define CORE_C6 const rm_cosmo_params *, double, double, double, double, double, double, double *, rm_cosmo_error_detail *
#define EXTRA_C4 , a, b, d, e
#define EXTRA_C6 , a, b, d, e, f, g
#define EXTRA_C
#define EXTRA_CZ , z
#define EXTRA_CZZ , z, z2
#define HELPER(shape) \
    typedef int32_t (*Core##shape)(CORE_##shape); \
    static XLOPER12 *call_##shape(Core##shape core, ARGS_##shape) \
    { \
        rm_cosmo_params params; \
        const int error = model(c, &params); \
        if (error != 0) { return error_result(error); } \
        double value = 0; \
        const int32_t status = core(&params EXTRA_##shape, &value, NULL); \
        return finish(status, value); \
    }
HELPER(C)
HELPER(CZ)
HELPER(CZZ)
HELPER(C4)
HELPER(C6)
#undef HELPER
typedef int32_t (*CoreB2)(double, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*CoreB5)(double, double, double, double, double, double *, rm_cosmo_error_detail *);
static XLOPER12 *call_B2(CoreB2 core, ARGS_B2)
{
    double value = 0;
    const int32_t status = core(a, b, &value, NULL);
    return finish(status, value);
}
static XLOPER12 *call_B5(CoreB5 core, ARGS_B5)
{
    double value = 0;
    const int32_t status = core(a, b, d, e, f, &value, NULL);
    return finish(status, value);
}
typedef XLOPER12 *XllResult;
#define UDF(fn, id, shape, help) XllResult WINAPI xll_##fn(ARGS_##shape) { return call_##shape(rm_cosmo_##fn, PASS_##shape); }
#include "udf_list.h"
#undef UDF
/* Sets and halos: model functions with three numbers, plain functions, functions with a text key. */
#define CORE_C3 const rm_cosmo_params *, double, double, double, double *, rm_cosmo_error_detail *
#define EXTRA_C3 , a, b, d
typedef int32_t (*CoreC3)(CORE_C3);
static XLOPER12 *call_C3(CoreC3 core, ARGS_C3)
{
    rm_cosmo_params params;
    const int error = model(c, &params);
    if (error != 0) { return error_result(error); }
    double value = 0;
    const int32_t status = core(&params EXTRA_C3, &value, NULL);
    return finish(status, value);
}
typedef int32_t (*CoreN3)(double, double, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*CoreN4)(double, double, double, double, double *, rm_cosmo_error_detail *);
static XLOPER12 *call_N3(CoreN3 core, ARGS_N3)
{
    double value = 0;
    const int32_t status = core(a, b, d, &value, NULL);
    return finish(status, value);
}
static XLOPER12 *call_N4(CoreN4 core, ARGS_N4)
{
    double value = 0;
    const int32_t status = core(a, b, d, e, &value, NULL);
    return finish(status, value);
}
/* The key is a text cell. It is copied to a C string; a name that is not plain ASCII is an unknown name. */
static int key_text(const XLOPER12 *key, char out[64])
{
    if (key == NULL || (key->xltype & 0xfffU) != xltypeStr || key->val.str == NULL) { return xlerrValue; }
    const size_t n = (size_t)key->val.str[0];
    if (n == 0 || n >= 64) { return xlerrNum; }
    for (size_t i = 0; i < n; ++i) {
        const XCHAR ch = key->val.str[i + 1];
        if (ch == 0 || ch > 127) { return xlerrNum; }
        out[i] = (char)ch;
    }
    out[n] = '\0';
    return 0;
}
typedef int32_t (*CoreK2)(const char *, double, double, double *, rm_cosmo_error_detail *);
static XLOPER12 *call_K2(CoreK2 core, const XLOPER12 *key, double a, double b)
{
    char name[64];
    const int error = key_text(key, name);
    if (error != 0) { return error_result(error); }
    double value = 0;
    const int32_t status = core(name, a, b, &value, NULL);
    return finish(status, value);
}
static _Thread_local XLOPER12 set_cells[11];
typedef int32_t (*CoreK1)(const char *, rm_cosmo_set_values *, rm_cosmo_error_detail *);
static XLOPER12 *call_K1(CoreK1 core, const XLOPER12 *key)
{
    char name[64];
    const int error = key_text(key, name);
    if (error != 0) { return error_result(error); }
    rm_cosmo_set_values v;
    memset(&v, 0, sizeof v);
    const int32_t status = core(name, &v, NULL);
    if (status != 0) { return finish(status, 0); }
    const double numbers[11] = {v.h0.value, v.om0.value, v.ode0.value, v.ob_h2.value, v.oc_h2.value, v.n_s.value,
        v.sigma8.value, v.t_cmb0, v.n_eff, v.sum_m_nu_ev, v.ob0};
    for (size_t i = 0; i < 11; ++i) {
        if (isnan(numbers[i])) { set_cells[i] = (XLOPER12){.val.err = xlerrNum, .xltype = xltypeErr}; }
        else { set_cells[i] = (XLOPER12){.val.num = numbers[i], .xltype = xltypeNum}; }
    }
    result = (XLOPER12){.val.array = {set_cells, 1, 11}, .xltype = xltypeMulti};
    return &result;
}
static int32_t rm_cosmo_cosmology_set(const char *key, rm_cosmo_set_values *out, rm_cosmo_error_detail *detail)
{
    return rm_cosmo_set_values_of(key, out, detail);
}
#define HUDF(fn, id, shape, labels, help) XllResult WINAPI xll_##fn(ARGS_##shape) { return call_##shape(rm_cosmo_##fn, PASS_##shape); }
#include "udf_halo.h"
#undef HUDF
#include "xll_u.h"
#define TYPES_C4 "QQBBBB$"
#define TYPES_C6 "QQBBBBBB$"
#define TYPES_B2 "QBB$"
#define TYPES_B5 "QBBBBB$"
#define TYPES_C "QQ$"
#define TYPES_CZ "QQB$"
#define TYPES_CZZ "QQBB$"
#define LABELS_C4 "c,n_s,normalization,omega_b,t_cmb"
#define LABELS_C6 "c,k,z,n_s,amplitude,omega_b,t_cmb"
#define LABELS_B2 "x,y"
#define LABELS_B5 "k,omega_m,omega_b,h,t_cmb"
#define LABELS_C "c"
#define LABELS_CZ "c,z"
#define LABELS_CZZ "c,z1,z2"
static const struct { const char *proc, *name, *types, *help, *labels; int count; } rows[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, "COSMO." #id, TYPES_##shape, help, LABELS_##shape, (int)sizeof(TYPES_##shape) + 7},
#include "udf_list.h"
#undef UDF
};
static int register_row(XLOPER12 *module, size_t i)
{
    const int inverse = strncmp(rows[i].proc, "xll_redshift_at_", 16) == 0;
    const int sound = strcmp(rows[i].proc, "xll_sound_horizon") == 0;
    const char *labels = rows[i].labels;
    const char *argument_help = "Redshift (dimensionless).";
    if (inverse) { labels = "c,value"; argument_help = "Target value: Mpc for distance, magnitudes for modulus, Gyr for time."; }
    if (strcmp(rows[i].proc, "xll_sigma8_from_amplitude") == 0) { labels = "c,n_s,amplitude,omega_b,t_cmb"; }
    if (strcmp(rows[i].proc, "xll_amplitude_from_sigma8") == 0) { labels = "c,n_s,sigma8,omega_b,t_cmb"; }
    if (strcmp(rows[i].types, TYPES_B2) == 0) { labels = "omega_b_h2,omega_m_h2"; argument_help = "Physical baryon density omega_b h^2 (dimensionless)."; }
    if (strcmp(rows[i].types, TYPES_B5) == 0) { argument_help = "Wave number k (h/Mpc)."; }
    if (sound) { labels = "c,ob0,z"; argument_help = "Baryon density fraction ob0 (dimensionless)."; }
    const char *strings[] = {rows[i].proc, rows[i].types, rows[i].name, labels, "ricemath cosmo", "", "", rows[i].help,
        "Cosmology range: H0 (km/s/Mpc), Om0, Ode0, Tcmb0 (K), Neff, dark energy code (0/1/2), w0, wa, kind (0 flat/1 curved).",
        argument_help,
        "Second redshift (dimensionless).", "Additional numeric argument.",
        "Additional numeric argument.", "Additional numeric argument.", "Additional numeric argument."};
    if (strcmp(rows[i].types, TYPES_B2) == 0) {
        strings[10] = "Physical matter density omega_m h^2 (dimensionless).";
    } else if (strcmp(rows[i].types, TYPES_B5) == 0) {
        strings[10] = "Matter density fraction omega_m (dimensionless).";
        strings[11] = "Baryon density fraction omega_b (dimensionless).";
        strings[12] = "Reduced Hubble constant h (dimensionless).";
        strings[13] = "CMB temperature t_cmb (K).";
    } else if (strcmp(rows[i].types, TYPES_C4) == 0) {
        strings[9] = "Spectral index n_s (dimensionless).";
        strings[10] = "Amplitude ((Mpc/h)^(3+n_s)) or sigma8 (dimensionless), as named.";
        strings[11] = "Baryon density fraction omega_b (dimensionless).";
        strings[12] = "CMB temperature t_cmb (K).";
    } else if (strcmp(rows[i].types, TYPES_C6) == 0) {
        strings[9] = "Wave number k (h/Mpc).";
        strings[10] = "Redshift z (dimensionless).";
        strings[11] = "Spectral index n_s (dimensionless).";
        strings[12] = "Amplitude ((Mpc/h)^(3+n_s)).";
        strings[13] = "Baryon density fraction omega_b (dimensionless).";
        strings[14] = "CMB temperature t_cmb (K).";
    }
    XCHAR storage[15][256];
    XLOPER12 values[15];
    XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum};
    for (size_t j = 0; j < 15; ++j) { values[j] = text(strings[j], storage[j]); }
    XLOPER12 *args[] = {module, &values[0], &values[1], &values[2], &values[3], &macro,
        &values[4], &values[5], &values[6], &values[7], &values[8], &values[9], &values[10], &values[11], &values[12], &values[13], &values[14]};
    XLOPER12 registered = {0};
    return excel(xlfRegister, rows[i].count, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
#define HTYPES_CZ "QQB$"
#define HTYPES_CZZ "QQBB$"
#define HTYPES_C3 "QQBBB$"
#define HTYPES_N3 "QBBB$"
#define HTYPES_N4 "QBBBB$"
#define HTYPES_K2 "QQBB$"
#define HTYPES_K1 "QQ$"
static const struct { const char *proc, *name, *types, *help, *labels; int count; } hrows[] = {
#define HUDF(fn, id, shape, labels, help) {"xll_" #fn, "COSMO." #id, HTYPES_##shape, help, labels, (int)sizeof(HTYPES_##shape) + 7},
#include "udf_halo.h"
#undef HUDF
};
static int register_h_row(XLOPER12 *module, size_t i)
{
    const char *strings[12] = {hrows[i].proc, hrows[i].types, hrows[i].name, hrows[i].labels, "ricemath cosmo", "", "", hrows[i].help};
    const char *label = hrows[i].labels;
    const size_t nargs = (size_t)hrows[i].count - 10;
    char names[4][48];
    for (size_t j = 0; j < nargs; ++j) {
        size_t n = strcspn(label, ",");
        if (n > 40) { n = 40; }
        memcpy(names[j], label, n);
        names[j][n] = '\0';
        label += label[n] == ',' ? n + 1 : n;
        strings[8 + j] = names[j];
    }
    static const char model_help[] = "Cosmology range: H0 (km/s/Mpc), Om0, Ode0, Tcmb0 (K), Neff, dark energy code (0/1/2), w0, wa, kind (0 flat/1 curved).";
    char help[4][160];
    for (size_t j = 0; j < nargs; ++j) {
        if (strcmp(names[j], "c") == 0) { strings[8 + j] = model_help; continue; }
        (void)snprintf(help[j], sizeof help[j], strcmp(names[j], "key") == 0 ? "Name of the set or relation (text)." :
            "Number: %s (the unit is in the function help).", names[j]);
        strings[8 + j] = help[j];
    }
    XCHAR storage[12][256];
    XLOPER12 values[12];
    XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum};
    XLOPER12 *args[2 + 8 + 4];
    size_t n = 0;
    args[n++] = module;
    for (size_t j = 0; j < 8 + nargs; ++j) {
        values[j] = text(strings[j], storage[j]);
        args[n++] = &values[j];
        if (j == 3) { args[n++] = &macro; }
    }
    XLOPER12 registered = {0};
    return excel(xlfRegister, hrows[i].count, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
static int register_u_row(XLOPER12 *module, size_t i)
{
    const size_t nargs = (size_t)urows[i].nin * 2;
    char help[300];
    (void)snprintf(help, sizeof help, "%s Gives value, standard deviation and note in one row (uncertainty form of COSMO.%s).",
        urows[i].help, urows[i].name + 6);
    const char *strings[10 + 14];
    strings[0] = urows[i].proc; strings[1] = urows[i].types; strings[2] = urows[i].name; strings[3] = urows[i].labels;
    strings[4] = "ricemath cosmo"; strings[5] = ""; strings[6] = ""; strings[7] = help;
    for (size_t j = 0; j < nargs; ++j) {
        strings[8 + j] = j < (size_t)urows[i].nin ? "Input value, as in the plain function (a range for the cosmology)."
            : "Standard deviation of the matching input; an empty cell counts as 0 (a range for the cosmology).";
    }
    if (urows[i].has_model != 0) {
        strings[8] = "Cosmology range: H0 (km/s/Mpc), Om0, Ode0, Tcmb0 (K), Neff, dark energy code (0/1/2), w0, wa, kind (0 flat/1 curved).";
        strings[8 + urows[i].nin] = "Standard deviations of the cosmology range, same cell layout; an empty cell counts as 0.";
    }
    XCHAR storage[10 + 14][256];
    XLOPER12 values[10 + 14];
    XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum};
    XLOPER12 *args[2 + 8 + 14];
    size_t n = 0;
    args[n++] = module;
    for (size_t j = 0; j < 8 + nargs; ++j) {
        values[j] = text(strings[j], storage[j]);
        args[n++] = &values[j];
        if (j == 3) { args[n++] = &macro; }
    }
    XLOPER12 registered = {0};
    return excel(xlfRegister, (int)n, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
#include "xll_catalog.h"
int WINAPI xlAutoOpen(void)
{
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&excel, (const void *)&address, sizeof excel);
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (register_row(&module, i) == 0) { ok = 0; break; }
    }
    for (size_t i = 0; ok != 0 && i < sizeof hrows / sizeof hrows[0]; ++i) {
        if (register_h_row(&module, i) == 0) { ok = 0; }
    }
    for (size_t i = 0; ok != 0 && i < sizeof urows / sizeof urows[0]; ++i) {
        if (register_u_row(&module, i) == 0) { ok = 0; }
    }
    if (ok != 0 && register_catalog(&module) == 0) { ok = 0; }
    XLOPER12 *args[] = {&module};
    (void)excel(xlFree, 1, args, NULL);
    return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action)
{
    static _Thread_local XCHAR storage[256];
    if (action == NULL) { return error_result(xlerrValue); }
    const int requested = (action->xltype == xltypeNum && action->val.num == 1) || (action->xltype == xltypeInt && action->val.w == 1);
    if (requested == 0) { return error_result(xlerrValue); }
    result = text("ricemath cosmo", storage);
    return &result;
}
