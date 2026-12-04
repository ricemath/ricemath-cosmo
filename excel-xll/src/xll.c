#include "xll_abi.h"
#include "ricemath_cosmo.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <string.h>
#include <stddef.h>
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
static int model(XLOPER12 *input, rm_cosmo_params *params)
{
    XLOPER12 multi = {0};
    XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (excel == NULL || input == NULL || excel(xlCoerce, 2, args, &multi) != xlretSuccess) { return xlerrValue; }
    double v[9] = {0, 0, 0, 0, 0, 0, -1, 0, 1};
    const int error = read_cells(&multi, v);
    XLOPER12 *release[] = {&multi};
    (void)excel(xlFree, 1, release, NULL);
    if (error != 0) { return error; }
    if (!(v[5] == 0 || v[5] == 1 || v[5] == 2) || !(v[8] == 0 || v[8] == 1)) { return xlerrNum; }
    *params = (rm_cosmo_params){v[0], v[1], v[2], v[3], v[4], v[6], v[7], (int32_t)v[8], (int32_t)v[5]};
    return 0;
}
typedef int32_t (*CoreCZ)(const rm_cosmo_params *, double, double *, rm_cosmo_error_detail *);
static XLOPER12 *call_cz(CoreCZ core, XLOPER12 *c, double z)
{
    rm_cosmo_params params;
    const int error = model(c, &params);
    if (error != 0) { return error_result(error); }
    double value = 0;
    const int32_t status = core(&params, z, &value, NULL);
    if (status != 0) {
        const int kind = rm_cosmo_error_kind(status);
        return error_result(kind == RM_COSMO_INVALID_INPUT || kind == RM_COSMO_NO_VALUE ? xlerrNum : xlerrValue);
    }
    result = (XLOPER12){.val.num = value, .xltype = xltypeNum};
    return &result;
}
typedef XLOPER12 *XllResult;
#define UDF(fn, id, shape, help) XllResult WINAPI xll_##fn(XLOPER12 *c, double z) { return call_##shape(rm_cosmo_##fn, c, z); }
#define call_CZ call_cz
#include "udf_list.h"
#undef call_CZ
#undef UDF
static const struct { const char *proc; const char *name; const char *types; const char *help; } rows[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, "COSMO." #id, "QQB$", help},
#include "udf_list.h"
#undef UDF
};
static int register_row(XLOPER12 *module, size_t i)
{
    const char *strings[] = {rows[i].proc, rows[i].types, rows[i].name, "c,z", "ricemath cosmo", "", "", rows[i].help,
        "Cosmology range of one row: H0 (km/s/Mpc), Om0, Ode0, Tcmb0 (K, optional), Neff (optional).",
        "Redshift (dimensionless, finite and at least 0)."};
    XCHAR storage[10][256];
    XLOPER12 values[10];
    XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum};
    for (size_t j = 0; j < 10; ++j) { values[j] = text(strings[j], storage[j]); }
    XLOPER12 *args[] = {module, &values[0], &values[1], &values[2], &values[3], &macro,
        &values[4], &values[5], &values[6], &values[7], &values[8], &values[9]};
    XLOPER12 registered = {0};
    return excel(xlfRegister, 12, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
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
