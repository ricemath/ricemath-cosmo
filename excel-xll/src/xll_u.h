/* Uncertainty functions (suffix _U), part of the XLL translation unit.
 * Each takes the inputs of the plain function in the same order, then one standard deviation
 * for each input in the same order. The result is one row: value, standard deviation, note.
 * An empty standard deviation cell counts as 0. */
#ifndef RICEMATH_XLL_U_H
#define RICEMATH_XLL_U_H
#include "ricemath_cosmo_uncertain.h"
typedef int32_t (*PropM)(const rm_cosmo_params *, const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_cosmo_error_detail *);
typedef int32_t (*PropB)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_cosmo_error_detail *);

static int read_sd_cells(XLOPER12 *input, double s[9])
{
    XLOPER12 multi = {0};
    XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (excel == NULL || input == NULL || excel(xlCoerce, 2, args, &multi) != xlretSuccess) { return xlerrValue; }
    int error = 0;
    if ((multi.xltype & 0xfffU) != xltypeMulti || multi.val.array.lparray == NULL ||
        multi.val.array.rows <= 0 || multi.val.array.columns <= 0 ||
        (int64_t)multi.val.array.rows * multi.val.array.columns > 9) {
        error = xlerrValue;
    } else {
        const size_t n = (size_t)((int64_t)multi.val.array.rows * multi.val.array.columns);
        for (size_t i = 0; i < n && error == 0; ++i) {
            const XLOPER12 *cell = &multi.val.array.lparray[i];
            if (cell->xltype == xltypeMissing || cell->xltype == xltypeNil) { s[i] = 0; }
            else if (cell->xltype == xltypeNum) { s[i] = cell->val.num; }
            else { error = xlerrValue; }
        }
    }
    XLOPER12 *release[] = {&multi};
    (void)excel(xlFree, 1, release, NULL);
    return error;
}

static const char *const MODEL_LABELS[7] = {"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa"};
static const char *input_label(const char *fn, const char *const *labels, size_t count, size_t k)
{
    if (strncmp(fn, "redshift_at_", 12) == 0) { return "value"; }
    if (strcmp(fn, "amplitude_from_sigma8") == 0 && k == 1) { return "sigma8"; }
    if (strcmp(fn, "sound_horizon") == 0) { return k == 0 ? "ob0" : "z"; }
    return k < count ? labels[k] : "input";
}

static _Thread_local XLOPER12 u_cells[3];
static _Thread_local XCHAR u_text[256];
static XLOPER12 *u_row(XLOPER12 first, XLOPER12 second, const char *note)
{
    u_cells[0] = first;
    u_cells[1] = second;
    u_cells[2] = text(note, u_text);
    result = (XLOPER12){.val.array = {u_cells, 1, 3}, .xltype = xltypeMulti};
    return &result;
}
static XLOPER12 *finish_u(int32_t status, const rm_cosmo_error_detail *detail, const double out[2], int32_t note,
    const char *fn, const char *const *labels, size_t count, size_t model_n)
{
    const int32_t kind = status & 0xff;
    if (kind == RM_COSMO_UNAVAILABLE) {
        const XLOPER12 na = {.val.err = xlerrNA, .xltype = xltypeErr};
        return u_row(na, na, detail->reason[0] != '\0' ? detail->reason : rm_cosmo_note_text(RM_COSMO_NOTE_UNAVAILABLE));
    }
    if (kind == RM_COSMO_BAD_STD_DEV || kind == RM_COSMO_BAD_CORRELATION) { return error_result(xlerrNum); }
    if (status != 0) { return finish(status, 0); }
    char note_text[128] = "";
    if ((note & 0xff) != 0) {
        const int32_t position = note >> 8;
        const char *name = NULL;
        if (position > 0) {
            const size_t k = (size_t)position - 1;
            name = k < model_n ? MODEL_LABELS[k] : input_label(fn, labels, count, k - model_n);
        }
        (void)snprintf(note_text, sizeof note_text, "%s%s%s", (note & 0xff) == RM_COSMO_NOTE_NEAR_LIMIT ? "near_limit" : "unavailable", name != NULL ? ": " : "", name != NULL ? name : "");
    }
    return u_row((XLOPER12){.val.num = out[0], .xltype = xltypeNum}, (XLOPER12){.val.num = out[1], .xltype = xltypeNum}, note_text);
}

static XLOPER12 *call_u_model(PropM prop, const char *fn, XLOPER12 *c, XLOPER12 *cs, const double *x, const double *xs,
    size_t n, const char *const *labels)
{
    rm_cosmo_params params;
    double v[9];
    double s[9] = {0};
    int error = model_full(c, &params, v);
    if (error == 0) { error = read_sd_cells(cs, s); }
    if (error != 0) { return error_result(error); }
    const size_t pick[7] = {0, 1, 2, 3, 4, 6, 7};
    double value[13];
    double sd[13];
    for (size_t i = 0; i < 7; ++i) { value[i] = v[pick[i]]; sd[i] = s[pick[i]]; }
    for (size_t i = 0; i < n; ++i) { value[7 + i] = x[i]; sd[7 + i] = xs[i]; }
    double out[2] = {0, 0};
    int32_t note = 0;
    rm_cosmo_error_detail detail;
    memset(&detail, 0, sizeof detail);
    const int32_t status = prop(&params, value, sd, NULL, &out[0], &out[1], &note, NULL, &detail);
    return finish_u(status, &detail, out, note, fn, labels, n, 7);
}
static XLOPER12 *call_u_plain(PropB prop, const char *fn, const double *x, const double *xs, const char *const *labels, size_t n)
{
    double out[2] = {0, 0};
    int32_t note = 0;
    rm_cosmo_error_detail detail;
    memset(&detail, 0, sizeof detail);
    const int32_t status = prop(x, xs, NULL, &out[0], &out[1], &note, NULL, &detail);
    return finish_u(status, &detail, out, note, fn, labels, n, 0);
}

#define UARGS_C XLOPER12 *c, XLOPER12 *cs
#define UARGS_CZ XLOPER12 *c, double z, XLOPER12 *cs, double sz
#define UARGS_CZZ XLOPER12 *c, double z, double z2, XLOPER12 *cs, double sz, double sz2
#define UARGS_C4 XLOPER12 *c, double a, double b, double d, double e, XLOPER12 *cs, double sa, double sb, double sd, double se
#define UARGS_C6 XLOPER12 *c, double a, double b, double d, double e, double f, double g, XLOPER12 *cs, double sa, double sb, double sd, double se, double sf, double sg
#define UARGS_B2 double a, double b, double sa, double sb
#define UARGS_B5 double a, double b, double d, double e, double f, double sa, double sb, double sd, double se, double sf

static const char *const LAB_CZ[] = {"z"};
static const char *const LAB_CZZ[] = {"z1", "z2"};
static const char *const LAB_C4[] = {"n_s", "amplitude", "omega_b", "t_cmb"};
static const char *const LAB_C6[] = {"k", "z", "n_s", "amplitude", "omega_b", "t_cmb"};
static const char *const LAB_B2[] = {"omega_b_h2", "omega_m_h2"};
static const char *const LAB_B5[] = {"k", "omega_m", "omega_b", "h", "t_cmb"};
#define UDEF_C(fn) const PropM p = rm_cosmo_##fn##_propagate; return call_u_model(p, #fn, c, cs, NULL, NULL, 0, NULL);
#define UDEF_CZ(fn) const PropM p = rm_cosmo_##fn##_propagate; const double x[] = {z}; const double xs[] = {sz}; return call_u_model(p, #fn, c, cs, x, xs, 1, LAB_CZ);
#define UDEF_CZZ(fn) const PropM p = rm_cosmo_##fn##_propagate; const double x[] = {z, z2}; const double xs[] = {sz, sz2}; return call_u_model(p, #fn, c, cs, x, xs, 2, LAB_CZZ);
#define UDEF_C4(fn) const PropM p = rm_cosmo_##fn##_propagate; const double x[] = {a, b, d, e}; const double xs[] = {sa, sb, sd, se}; return call_u_model(p, #fn, c, cs, x, xs, 4, LAB_C4);
#define UDEF_C6(fn) const PropM p = rm_cosmo_##fn##_propagate; const double x[] = {a, b, d, e, f, g}; const double xs[] = {sa, sb, sd, se, sf, sg}; return call_u_model(p, #fn, c, cs, x, xs, 6, LAB_C6);
#define UDEF_B2(fn) const PropB q = rm_cosmo_##fn##_propagate; const double x[] = {a, b}; const double xs[] = {sa, sb}; return call_u_plain(q, #fn, x, xs, LAB_B2, 2);
#define UDEF_B5(fn) const PropB q = rm_cosmo_##fn##_propagate; const double x[] = {a, b, d, e, f}; const double xs[] = {sa, sb, sd, se, sf}; return call_u_plain(q, #fn, x, xs, LAB_B5, 5);
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn##_u(UARGS_##shape);
#include "udf_list.h"
#undef UDF
#define UDF(fn, id, shape, help) XllResult WINAPI xll_##fn##_u(UARGS_##shape) { UDEF_##shape(fn) }
#include "udf_list.h"
#undef UDF

#define UTYPES_C "QQQ$"
#define UTYPES_CZ "QQBQB$"
#define UTYPES_CZZ "QQBBQBB$"
#define UTYPES_C4 "QQBBBBQBBBB$"
#define UTYPES_C6 "QQBBBBBBQBBBBBB$"
#define UTYPES_B2 "QBBBB$"
#define UTYPES_B5 "QBBBBBBBBBB$"
#define ULABELS_C "c,c_sd"
#define ULABELS_CZ "c,z,c_sd,z_sd"
#define ULABELS_CZZ "c,z1,z2,c_sd,z1_sd,z2_sd"
#define ULABELS_C4 "c,a,b,d,e,c_sd,a_sd,b_sd,d_sd,e_sd"
#define ULABELS_C6 "c,k,z,n_s,amplitude,omega_b,t_cmb,c_sd,k_sd,z_sd,n_s_sd,amplitude_sd,omega_b_sd,t_cmb_sd"
#define ULABELS_B2 "x,y,x_sd,y_sd"
#define ULABELS_B5 "k,omega_m,omega_b,h,t_cmb,k_sd,omega_m_sd,omega_b_sd,h_sd,t_cmb_sd"
#define UNIN_C 1
#define UNIN_CZ 2
#define UNIN_CZZ 3
#define UNIN_C4 5
#define UNIN_C6 7
#define UNIN_B2 2
#define UNIN_B5 5
#define UMODEL_C 1
#define UMODEL_CZ 1
#define UMODEL_CZZ 1
#define UMODEL_C4 1
#define UMODEL_C6 1
#define UMODEL_B2 0
#define UMODEL_B5 0
static const struct { const char *proc, *name, *types, *help, *labels; int nin, has_model; } urows[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn "_u", "COSMO." #id "_U", UTYPES_##shape, help, ULABELS_##shape, UNIN_##shape, UMODEL_##shape},
#include "udf_list.h"
#undef UDF
};
#endif
