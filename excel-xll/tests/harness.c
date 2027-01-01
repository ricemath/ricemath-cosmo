#include "xll_abi.h"
#include "ricemath_cosmo.h"
#include <stddef.h>
#include <wchar.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <math.h>

#define TYPES_B2 L"QBB$"
#define TYPES_B5 L"QBBBBB$"
#define TYPES_C L"QQ$"
#define TYPES_CZ L"QQB$"
#define TYPES_CZZ L"QQBB$"
#include "replay.h"
#include "docs.h"
#include "structure.h"
#include "uncertain.h"
static unsigned seen[sizeof rows / sizeof rows[0]];
static unsigned seen_u[sizeof rows / sizeof rows[0]];
static int failures;
static int frees;
static int reject_coerce;
static int reject_register;
static int equal_text(const XLOPER12 *op, const XCHAR *s)
{
    const size_t n = wcslen(s);
    return op->xltype == xltypeStr && op->val.str != NULL &&
           op->val.str[0] == n && wmemcmp(op->val.str + 1, s, n) == 0;
}
#include "halo.h"
#include "catalog.h"
static void record_registration(XLOPER12 **args)
{
    int found = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (equal_text(args[3], rows[i].name)) {
            ++seen[i]; found = 1;
            if (!equal_text(args[1], rows[i].proc) || !equal_text(args[9], rows[i].help) || !equal_text(args[2], rows[i].types)) { ++failures; }
        }
    }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        const size_t n = wcslen(rows[i].name);
        const size_t m = wcslen(rows[i].proc);
        if (args[3]->xltype == xltypeStr && args[3]->val.str[0] == n + 2 &&
            wmemcmp(args[3]->val.str + 1, rows[i].name, n) == 0 && wmemcmp(args[3]->val.str + 1 + n, L"_U", 2) == 0) {
            ++seen_u[i]; found = 1;
            if (args[1]->val.str[0] != m + 2 || wmemcmp(args[1]->val.str + 1, rows[i].proc, m) != 0 ||
                wmemcmp(args[1]->val.str + 1 + m, L"_u", 2) != 0) { ++failures; }
        }
    }
    if (found == 0 && halo_record(args) != 0) { found = 1; }
    if (found == 0 && catalog_record(args) != 0) { found = 1; }
    if (found == 0 ||
        !equal_text(args[6], L"ricemath cosmo")) { ++failures; }
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out)
{
    static XCHAR name[] = L"\x0007harness";
    if (fn == xlGetName && count == 0) {
        *out = (XLOPER12){.val.str = name, .xltype = xltypeStr};
    } else if (fn == xlFree && count == 1) {
        ++frees;
    } else if (fn == xlCoerce && count == 2 && args[1]->val.w == xltypeMulti) {
        if (reject_coerce != 0) { return 1; }
        *out = *args[0]; out->xltype |= xlbitXLFree;
    } else if (fn == xlfRegister && count >= 11 && count <= 28) {
        if (reject_register != 0) { return 1; }
        record_registration(args);
        *out = (XLOPER12){.val.num = 1, .xltype = xltypeNum};
    } else { ++failures; return 1; }
    return xlretSuccess;
}
static void check(int ok)
{
    if (ok == 0) { ++failures; }
}
static void check_plain(FARPROC address, size_t i)
{
    double expected = 0;
    int32_t status = 0;
    if (rows[i].shape == B2) { status = rows[i].core.B2(0.022, 0.14, &expected, NULL); }
    else { status = rows[i].core.B5(0.1, 0.3, 0.05, 0.7, 2.725, &expected, NULL); }
    if (status != 0) { fprintf(stderr, "plain %s: core status %d\n", rows[i].symbol, (int)status); }
    const XLOPER12 *result = invoke(address, rows[i].shape, NULL, rows[i].shape == B2 ? 0.022 : 0.1, 0.14);
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    memcpy(&actual_bits, &result->val.num, sizeof actual_bits);
    memcpy(&expected_bits, &expected, sizeof expected_bits);
    if (result->xltype != xltypeNum || actual_bits != expected_bits) { fprintf(stderr, "plain %s: got %.17g want %.17g\n", rows[i].symbol, result->val.num, expected); }
    check(status == 0 && result->xltype == xltypeNum && actual_bits == expected_bits);
    result = invoke(address, rows[i].shape, NULL, -1, 0.14);
    if (result->xltype != xltypeErr) { fprintf(stderr, "plain %s: -1 accepted\n", rows[i].symbol); }
    check(result->xltype == xltypeErr);
    result = invoke(address, rows[i].shape, NULL, NAN, NAN);
    if (result->xltype != xltypeErr || result->val.err != xlerrNum) { fprintf(stderr, "plain %s: NaN type %d\n", rows[i].symbol, (int)result->xltype); }
    check(result->xltype == xltypeErr && result->val.err == xlerrNum);
}
static void check_udf(HMODULE dll, size_t i)
{
    FARPROC address = GetProcAddress(dll, rows[i].symbol);
    check(address != NULL);
    if (address == NULL) { return; }
    rm_cosmo_params params = {70, 0.3, 0.7, 0, 0, -1, 0, 1, 0};
    double values[] = {70, 0.3, 0.7, 0, 0, 0, -1, 0, 1};
    if (strcmp(rows[i].symbol, "xll_sound_horizon") == 0) {
        params.t_cmb0 = values[3] = 2.725; params.n_eff = values[4] = 3.046;
    }
    if (rows[i].shape == B2 || rows[i].shape == B5) { check_plain(address, i); return; }
    XLOPER12 cells[9];
    for (size_t j = 0; j < 9; ++j) { cells[j] = (XLOPER12){.val.num = values[j], .xltype = xltypeNum}; }
    XLOPER12 range = {.val.array = {cells, 3, 3}, .xltype = xltypeMulti};
    double expected = 0;
    int32_t status = 0;
    switch (rows[i].shape) {
    case C: status = rows[i].core.C(&params, &expected, NULL); break;
    case CZ: status = rows[i].core.CZ(&params, 1, &expected, NULL); break;
    case C4: status = rows[i].core.C4(&params, 1, 1, 0.05, 2.725, &expected, NULL); break;
    case C6: status = rows[i].core.C6(&params, 1, 1, 0.96, 25000, 0.05, 2.725, &expected, NULL); break;
    case CZZ: status = rows[i].core.CZZ(&params, 0.05, 1, &expected, NULL); break;
    case B2: case B5: break;
    }
    check(status == 0);
    const XLOPER12 *result = invoke(address, rows[i].shape, &range, rows[i].shape == CZZ ? 0.05 : 1, 1);
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    memcpy(&actual_bits, &result->val.num, sizeof actual_bits);
    memcpy(&expected_bits, &expected, sizeof expected_bits);
    check(result->xltype == xltypeNum && actual_bits == expected_bits);
    if (rows[i].shape != C) {
        result = invoke(address, rows[i].shape, &range, NAN, NAN);
        check(result->xltype == xltypeErr && result->val.err == xlerrNum);
    }
    cells[5].val.num = 0.5;
    result = invoke(address, rows[i].shape, &range, 1, 2);
    check(result->xltype == xltypeErr && result->val.err == xlerrNum);
    XLOPER12 bad_cells[3] = {{.xltype = xltypeStr}};
    XLOPER12 bad_range = {.val.array = {bad_cells, 1, 3}, .xltype = xltypeMulti};
    result = invoke(address, rows[i].shape, &bad_range, 1, 2);
    check(result->xltype == xltypeErr && result->val.err == xlerrValue);
    range.val.array.rows = 0;
    result = invoke(address, rows[i].shape, &range, 1, 2);
    check(result->xltype == xltypeErr);
    reject_coerce = 1;
    result = invoke(address, rows[i].shape, &range, 1, 2);
    check(result->xltype == xltypeErr && result->val.err == xlerrValue);
    reject_coerce = 0;
}
static void check_manager(HMODULE dll)
{
    typedef XLOPER12 *(WINAPI *Info)(const XLOPER12 *);
    Info info = NULL;
    FARPROC address = GetProcAddress(dll, "xlAddInManagerInfo12");
    memcpy((void *)&info, (const void *)&address, sizeof info);
    check(info != NULL);
    if (info == NULL) { return; }
    const XLOPER12 action = {.val.w = 1, .xltype = xltypeInt};
    check(equal_text(info(&action), L"ricemath cosmo"));
    check(info(NULL)->xltype == xltypeErr);
}
int main(int argc, char **argv)
{
    if (argc != 4) { return 2; }
    XCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Auto)(void);
    Auto open = NULL;
    Auto close = NULL;
    FARPROC address = GetProcAddress(dll, "xlAutoOpen");
    memcpy((void *)&open, (const void *)&address, sizeof open);
    address = GetProcAddress(dll, "xlAutoClose");
    memcpy((void *)&close, (const void *)&address, sizeof close);
    check(open != NULL && close != NULL);
    if (open != NULL && close != NULL) {
        check(open() == 1); check_manager(dll);
        for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
            check(seen[i] == 1); check(seen_u[i] == 1); check_udf(dll, i);
        }
        check(check_docs(dll) == 0);
        check(check_structure(dll) == 0);
        check(check_halo(dll) == 0);
        check(check_catalog(dll) == 0);
        check(check_uncertain(dll) == 0);
        check(check_coverage(argv[3]) == 0);
        check(replay(dll, argv[2]) == 0);
        reject_register = 1; check(open() == 0);
        check(close() == 1); check(frees > 0);
    }
    check(FreeLibrary(dll) != 0);
    printf("XLL: %u UDFs, registration and edge cases: %d failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures != 0;
}
