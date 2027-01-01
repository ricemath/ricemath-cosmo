/* MEX gateway over the ricemath cosmology C library: one translation unit. */
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_cosmo_mex_table.h"

#define RMX_MAX_ARGS 8U
#define RMX_PARAM_COUNT 9U
#define RMX_MAX_OUT 8U
#define RMX_FIRST_ARG 3U
#define RMX_EXTRA_COUNT 6U

static const char *const rmx_extra_names[RMX_EXTRA_COUNT] = {
    "halo_concentration", "halo_multiplicity", "set_count",
    "set_key",            "set_values_of",     "set_params",
};

static void fail(int32_t status, const rm_cosmo_error_detail *d)
{
    char id[96];
    const int32_t kind = status % 256;
    const char *kind_name = rm_cosmo_error_kind_name(status);
    if (kind == RM_COSMO_BAD_STD_DEV) {
        kind_name = "bad_std_dev";
    } else if (kind == RM_COSMO_BAD_CORRELATION) {
        kind_name = "bad_correlation";
    } else if (kind == RM_COSMO_UNAVAILABLE) {
        kind_name = "unavailable";
    }
    (void)snprintf(id, sizeof id, "ricemath:cosmo:%s", kind_name);
    if (d->field[0] != '\0') {
        mexErrMsgIdAndTxt(id, "%s: %s", d->field, d->reason);
    }
    mexErrMsgIdAndTxt(id, "%s", d->reason);
}

static void invalid(const char *text)
{
    mexErrMsgIdAndTxt("ricemath:cosmo:invalid_input", "%s", text);
}

static const rmx_entry *lookup(const char *name)
{
    for (size_t i = 0; i < RMX_COUNT; i++) {
        if (strcmp(rmx_table[i].name, name) == 0) {
            return &rmx_table[i];
        }
    }
    return NULL;
}

static int is_real(const mxArray *a)
{
    return mxIsDouble(a) && !mxIsComplex(a);
}

static void check_params(const mxArray *p)
{
    if (!is_real(p) || mxGetNumberOfElements(p) != RMX_PARAM_COUNT) {
        invalid("params must be a real vector of 9 elements");
    }
    const double *v = mxGetPr(p);
    for (size_t i = 0; i < RMX_PARAM_COUNT; i++) {
        if (i >= 7U && !(v[i] >= 0.0 && v[i] <= 2.0)) {
            invalid("kind and dark_energy must be in 0 to 2");
        }
    }
}

static int same_shape(const mxArray *a, const mxArray *b)
{
    const mwSize n = mxGetNumberOfDimensions(a);
    if (n != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    const mwSize *da = mxGetDimensions(a);
    const mwSize *db = mxGetDimensions(b);
    for (mwSize i = 0; i < n; i++) {
        if (da[i] != db[i]) {
            return 0;
        }
    }
    return 1;
}

/* The shape source is the first argument that is not a scalar, else the first. */
static const mxArray *shape_of(const rmx_entry *e, const mxArray *prhs[])
{
    const mxArray *shape = NULL;
    for (size_t k = 0; k < e->nargs; k++) {
        const mxArray *a = prhs[RMX_FIRST_ARG + k];
        if (!is_real(a)) {
            invalid("arguments must be real numeric arrays");
        }
        if (mxGetNumberOfElements(a) == 1U) {
            continue;
        }
        if (shape != NULL && !same_shape(shape, a)) {
            invalid("array arguments must have the same size");
        }
        shape = a;
    }
    if (shape == NULL && e->nargs > 0U) {
        shape = prhs[RMX_FIRST_ARG];
    }
    return shape;
}

static mxArray *make_array(const mxArray *shape)
{
    if (shape == NULL) {
        return mxCreateDoubleScalar(0.0);
    }
    return mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                mxDOUBLE_CLASS, mxREAL);
}

static void compute(const rmx_entry *e, const mxArray *prhs[], mxArray *outs[], size_t n)
{
    const int single = mxGetScalar(prhs[1]) != 0.0;
    const double *p = mxGetPr(prhs[2]);
    for (size_t i = 0; i < n; i++) {
        double a[RMX_MAX_ARGS] = {0.0};
        double out[RMX_MAX_OUT] = {0.0};
        rm_cosmo_error_detail d;
        (void)memset(&d, 0, sizeof d);
        for (size_t k = 0; k < e->nargs; k++) {
            const mxArray *arg = prhs[RMX_FIRST_ARG + k];
            a[k] = mxGetPr(arg)[mxGetNumberOfElements(arg) == 1U ? 0U : i];
        }
        const int32_t status = e->call(single, p, a, out, &d);
        if (status != 0) {
            fail(status, &d);
        }
        for (size_t j = 0; j < e->nout; j++) {
            mxGetPr(outs[j])[i] = out[j];
        }
    }
}

/* Read a number or a scalar struct with value and std_dev; a number has deviation 0. */
static void read_measured(const mxArray *a, const char *name, double *v, double *s)
{
    char text[160];
    if (mxIsStruct(a)) {
        const mxArray *fv = mxGetNumberOfElements(a) == 1U ? mxGetField(a, 0, "value") : NULL;
        const mxArray *fs = fv == NULL ? NULL : mxGetField(a, 0, "std_dev");
        if (fs == NULL || !is_real(fv) || !is_real(fs) || mxGetNumberOfElements(fv) != 1U ||
            mxGetNumberOfElements(fs) != 1U) {
            (void)snprintf(text, sizeof text,
                           "%s: a measured input must be a scalar struct with real scalar "
                           "fields value and std_dev",
                           name);
            invalid(text);
        }
        *v = mxGetScalar(fv);
        *s = mxGetScalar(fs);
        return;
    }
    if (!is_real(a) || mxGetNumberOfElements(a) != 1U) {
        (void)snprintf(text, sizeof text,
                       "%s: with a measured input every argument must be a real scalar or a "
                       "scalar struct",
                       name);
        invalid(text);
    }
    *v = mxGetScalar(a);
    *s = 0.0;
}

static void warn_notes(const rmx_entry *e, double note_value, mxArray *reasons)
{
    const int32_t note = (int32_t)note_value;
    const int32_t kind = note % 256;
    const int32_t at = note / 256;
    if (kind == RM_COSMO_NOTE_NEAR_LIMIT) {
        const size_t count = e->nmodel + e->nargs;
        const char *who = at > 0 && (size_t)at <= count ? e->uargs[at - 1] : "";
        mexWarnMsgIdAndTxt("ricemath:cosmo:near_limit", "near_limit %s: %s", who,
                           rm_cosmo_note_text(kind));
    } else if (kind == RM_COSMO_NOTE_UNAVAILABLE) {
        mxSetCell(reasons, 0, mxCreateString(rm_cosmo_note_text(kind)));
    }
}

/* The measured path: reached only when an argument is not a plain real array. */
static void run_measured(const rmx_entry *e, mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    double v[RMX_MAX_VALUES] = {0.0};
    double s[RMX_MAX_VALUES] = {0.0};
    double out[RMX_MAX_VALUES + 3U] = {0.0};
    rm_cosmo_error_detail d;
    (void)memset(&d, 0, sizeof d);
    if (e->ucall == NULL) {
        invalid("this function takes no measured inputs");
        return;
    }
    const double *p = mxGetPr(prhs[2]);
    for (size_t k = 0; k < e->nmodel; k++) {
        v[k] = p[k];
    }
    for (size_t k = 0; k < e->nargs; k++) {
        read_measured(prhs[RMX_FIRST_ARG + k], e->uargs[e->nmodel + k], &v[e->nmodel + k],
                      &s[e->nmodel + k]);
    }
    const double *corr = NULL;
    const size_t n = e->nmodel + e->nargs;
    if (nrhs > (int)(RMX_FIRST_ARG + e->nargs)) {
        const mxArray *m = prhs[RMX_FIRST_ARG + e->nargs];
        if (!is_real(m) || mxGetNumberOfElements(m) != n * n) {
            invalid("correlation: must be a real square matrix over the model fields and arguments");
        }
        corr = mxGetPr(m);
    }
    const int32_t status = e->ucall(mxGetScalar(prhs[1]) != 0.0, p, v, s, corr, out, &d);
    if (status != 0) {
        fail(status, &d);
    }
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    const int unavailable = ((int32_t)out[2]) % 256 == RM_COSMO_NOTE_UNAVAILABLE;
    mxArray *reasons = mxCreateCellMatrix(1, unavailable ? 1 : 0);
    warn_notes(e, out[2], reasons);
    mxArray *grad = mxCreateDoubleMatrix(1, (mwSize)e->nargs, mxREAL);
    for (size_t k = 0; k < e->nargs; k++) {
        mxGetPr(grad)[k] = out[3U + e->nmodel + k];
    }
    plhs[0] = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetFieldByNumber(plhs[0], 0, 0, mxCreateDoubleScalar(out[0]));
    mxSetFieldByNumber(plhs[0], 0, 1, mxCreateDoubleScalar(out[1]));
    mxSetFieldByNumber(plhs[0], 0, 2, grad);
    mxSetFieldByNumber(plhs[0], 0, 3, reasons);
}

static int has_struct(const rmx_entry *e, const mxArray *prhs[], int nrhs)
{
    if (nrhs > (int)(RMX_FIRST_ARG + e->nargs)) {
        return 1;
    }
    for (size_t k = 0; k < e->nargs; k++) {
        if (!is_real(prhs[RMX_FIRST_ARG + k]) && mxIsStruct(prhs[RMX_FIRST_ARG + k])) {
            return 1;
        }
    }
    return 0;
}

static void run(const rmx_entry *e, mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    if (has_struct(e, prhs, nrhs)) {
        run_measured(e, plhs, prhs, nrhs);
        return;
    }
    const mxArray *shape = shape_of(e, prhs);
    const size_t n = shape == NULL ? 1U : mxGetNumberOfElements(shape);
    mxArray *outs[RMX_MAX_OUT];
    for (size_t j = 0; j < e->nout; j++) {
        outs[j] = make_array(shape);
    }
    compute(e, prhs, outs, n);
    if (e->nout == 1U) {
        plhs[0] = outs[0];
        return;
    }
    const char *fields[RMX_MAX_OUT];
    for (size_t j = 0; j < e->nout; j++) {
        fields[j] = rmx_model_fields[j];
    }
    plhs[0] = mxCreateStructMatrix(1, 1, (int)e->nout, fields);
    for (size_t j = 0; j < e->nout; j++) {
        mxSetFieldByNumber(plhs[0], 0, (int)j, outs[j]);
    }
}

static void command(const char *name, mxArray *plhs[])
{
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_cosmo_version());
        return;
    }
    plhs[0] = mxCreateCellMatrix(1, (mwSize)(RMX_COUNT + RMX_EXTRA_COUNT));
    for (size_t i = 0; i < RMX_COUNT; i++) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rmx_table[i].name));
    }
    for (size_t i = 0; i < RMX_EXTRA_COUNT; i++) {
        mxSetCell(plhs[0], (mwIndex)(RMX_COUNT + i), mxCreateString(rmx_extra_names[i]));
    }
}

static int32_t eval_keyed(int is_conc, int single, const char *key, double x0, double x1,
                          double *res, rm_cosmo_error_detail *d)
{
    if (single != 0) {
        float fres = 0.0F;
        const int32_t st =
            is_conc ? rm_cosmo_halo_concentration_f32(key, (float)x0, (float)x1, &fres, d)
                    : rm_cosmo_halo_multiplicity_f32(key, (float)x0, (float)x1, &fres, d);
        *res = (double)fres;
        return st;
    }
    return is_conc ? rm_cosmo_halo_concentration(key, x0, x1, res, d)
                   : rm_cosmo_halo_multiplicity(key, x0, x1, res, d);
}

static void run_keyed(const char *name, mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    char key[128];
    if (nrhs != 5 || !is_real(prhs[1]) || mxGetNumberOfElements(prhs[1]) != 1U ||
        mxGetString(prhs[2], key, sizeof key) != 0 || !is_real(prhs[3]) || !is_real(prhs[4])) {
        invalid("expected (name, single, key, a1, a2)");
        return;
    }
    const mxArray *a0 = prhs[3];
    const mxArray *a1 = prhs[4];
    const size_t n0 = mxGetNumberOfElements(a0);
    const size_t n1 = mxGetNumberOfElements(a1);
    const mxArray *shape = n0 != 1U ? a0 : a1;
    if (n0 != 1U && n1 != 1U && !same_shape(a0, a1)) {
        invalid("array arguments must have the same size");
        return;
    }
    const int single = mxGetScalar(prhs[1]) != 0.0;
    const int is_conc = strcmp(name, "halo_concentration") == 0;
    const size_t n = mxGetNumberOfElements(shape);
    mxArray *out_arr = make_array(shape);
    for (size_t i = 0; i < n; i++) {
        const double x0 = mxGetPr(a0)[n0 == 1U ? 0U : i];
        const double x1 = mxGetPr(a1)[n1 == 1U ? 0U : i];
        rm_cosmo_error_detail d;
        (void)memset(&d, 0, sizeof d);
        double res = 0.0;
        const int32_t st = eval_keyed(is_conc, single, key, x0, x1, &res, &d);
        if (st != 0) {
            fail(st, &d);
        }
        mxGetPr(out_arr)[i] = res;
    }
    plhs[0] = out_arr;
}

static mxArray *set_number_vec(const rm_cosmo_set_number *n)
{
    mxArray *v = mxCreateDoubleMatrix(1, 3, mxREAL);
    double *p = mxGetPr(v);
    p[0] = n->value;
    p[1] = n->err_plus;
    p[2] = n->err_minus;
    return v;
}

static void run_set_values(mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    char key[128];
    if (nrhs != 2 || mxGetString(prhs[1], key, sizeof key) != 0) {
        invalid("set_values_of expects one string key");
        return;
    }
    rm_cosmo_set_values v;
    rm_cosmo_error_detail d;
    (void)memset(&v, 0, sizeof v);
    (void)memset(&d, 0, sizeof d);
    const int32_t st = rm_cosmo_set_values_of(key, &v, &d);
    if (st != 0) {
        fail(st, &d);
    }
    const char *fields[11] = {"h0", "om0", "ode0", "ob_h2", "oc_h2", "n_s",
                              "sigma8", "t_cmb0", "n_eff", "sum_m_nu_ev", "ob0"};
    plhs[0] = mxCreateStructMatrix(1, 1, 11, fields);
    mxSetFieldByNumber(plhs[0], 0, 0, set_number_vec(&v.h0));
    mxSetFieldByNumber(plhs[0], 0, 1, set_number_vec(&v.om0));
    mxSetFieldByNumber(plhs[0], 0, 2, set_number_vec(&v.ode0));
    mxSetFieldByNumber(plhs[0], 0, 3, set_number_vec(&v.ob_h2));
    mxSetFieldByNumber(plhs[0], 0, 4, set_number_vec(&v.oc_h2));
    mxSetFieldByNumber(plhs[0], 0, 5, set_number_vec(&v.n_s));
    mxSetFieldByNumber(plhs[0], 0, 6, set_number_vec(&v.sigma8));
    mxSetFieldByNumber(plhs[0], 0, 7, mxCreateDoubleScalar(v.t_cmb0));
    mxSetFieldByNumber(plhs[0], 0, 8, mxCreateDoubleScalar(v.n_eff));
    mxSetFieldByNumber(plhs[0], 0, 9, mxCreateDoubleScalar(v.sum_m_nu_ev));
    mxSetFieldByNumber(plhs[0], 0, 10, mxCreateDoubleScalar(v.ob0));
}

static void run_set_params(mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    char key[128];
    if (nrhs != 3 || mxGetString(prhs[1], key, sizeof key) != 0 || !is_real(prhs[2]) ||
        mxGetNumberOfElements(prhs[2]) != 1U) {
        invalid("set_params expects (key, use_radiation)");
        return;
    }
    rm_cosmo_params p;
    rm_cosmo_error_detail d;
    (void)memset(&p, 0, sizeof p);
    (void)memset(&d, 0, sizeof d);
    const int32_t st = rm_cosmo_set_params(key, mxGetScalar(prhs[2]) != 0.0 ? 1 : 0, &p, &d);
    if (st != 0) {
        fail(st, &d);
    }
    const char *fields[9] = {"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "kind", "dark_energy"};
    plhs[0] = mxCreateStructMatrix(1, 1, 9, fields);
    mxSetFieldByNumber(plhs[0], 0, 0, mxCreateDoubleScalar(p.h0));
    mxSetFieldByNumber(plhs[0], 0, 1, mxCreateDoubleScalar(p.om0));
    mxSetFieldByNumber(plhs[0], 0, 2, mxCreateDoubleScalar(p.ode0));
    mxSetFieldByNumber(plhs[0], 0, 3, mxCreateDoubleScalar(p.t_cmb0));
    mxSetFieldByNumber(plhs[0], 0, 4, mxCreateDoubleScalar(p.n_eff));
    mxSetFieldByNumber(plhs[0], 0, 5, mxCreateDoubleScalar(p.w0));
    mxSetFieldByNumber(plhs[0], 0, 6, mxCreateDoubleScalar(p.wa));
    mxSetFieldByNumber(plhs[0], 0, 7, mxCreateDoubleScalar((double)p.kind));
    mxSetFieldByNumber(plhs[0], 0, 8, mxCreateDoubleScalar((double)p.dark_energy));
}

static int run_extra(const char *name, mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    if (strcmp(name, "halo_concentration") == 0 || strcmp(name, "halo_multiplicity") == 0) {
        run_keyed(name, plhs, prhs, nrhs);
        return 1;
    }
    if (strcmp(name, "set_count") == 0) {
        plhs[0] = mxCreateDoubleScalar((double)rm_cosmo_set_count());
        return 1;
    }
    if (strcmp(name, "set_key") == 0) {
        char buf[128];
        if (nrhs != 2 || !is_real(prhs[1]) || mxGetNumberOfElements(prhs[1]) != 1U) {
            invalid("set_key expects a scalar index");
            return 1;
        }
        const double raw = mxGetScalar(prhs[1]);
        if (raw < 0.0 || rm_cosmo_set_key((size_t)raw, buf, sizeof buf) != 0) {
            invalid("index: out of range");
            return 1;
        }
        plhs[0] = mxCreateString(buf);
        return 1;
    }
    if (strcmp(name, "set_values_of") == 0) {
        run_set_values(plhs, prhs, nrhs);
        return 1;
    }
    if (strcmp(name, "set_params") == 0) {
        run_set_params(plhs, prhs, nrhs);
        return 1;
    }
    return 0;
}

/* ---- Settings: the block is a uint8 row that holds the bytes of the C record. ---- */
#define RMX_BLOCK_ALIGN 16U
#define RMX_YAML_CAPACITY 65536U

typedef int32_t (*rmx_with1)(void *, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*rmx_with2)(void *, double, double, double *, rm_cosmo_error_detail *);
typedef struct {
    const char *name;
    size_t nin;
    rmx_with1 f1;
    rmx_with2 f2;
} rmx_with_entry;

static const rmx_with_entry rmx_with_table[] = {
    {"comoving_distance", 1U, rm_cosmo_settings_comoving_distance, NULL},
    {"luminosity_distance", 1U, rm_cosmo_settings_luminosity_distance, NULL},
    {"angular_diameter_distance", 1U, rm_cosmo_settings_angular_diameter_distance, NULL},
    {"distance_modulus", 1U, rm_cosmo_settings_distance_modulus, NULL},
    {"lookback_time", 1U, rm_cosmo_settings_lookback_time, NULL},
    {"age", 1U, rm_cosmo_settings_age, NULL},
    {"proper_kpc_per_arcsec", 1U, rm_cosmo_settings_proper_kpc_per_arcsec, NULL},
    {"luminosity_erg_s", 2U, NULL, rm_cosmo_settings_luminosity_erg_s},
    {"halo_radius_kpc", 2U, NULL, rm_cosmo_settings_halo_radius_kpc},
    {"halo_mass_msun", 2U, NULL, rm_cosmo_settings_halo_mass_msun},
    {"halo_concentration", 2U, NULL, rm_cosmo_settings_halo_concentration},
    {"halo_multiplicity", 2U, NULL, rm_cosmo_settings_halo_multiplicity},
};
#define RMX_WITH_COUNT (sizeof rmx_with_table / sizeof rmx_with_table[0])

/* A config error: the library gives the line and the byte range of the key in the text. */
static void fail_config(int32_t status, const rm_cosmo_error_detail *d, const char *text,
                        const char *key)
{
    char found[64];
    char id[96];
    const char *kind_name = rm_cosmo_error_kind_name(status);
    (void)snprintf(id, sizeof id, "ricemath:cosmo:%s", kind_name);
    found[0] = '\0';
    (void)snprintf(found, sizeof found, "%s", d->field[0] != '\0' ? d->field : key);
    if ((d->set & RM_COSMO_DETAIL_INDEX) != 0U) {
        const size_t len = text == NULL ? 0U : strlen(text);
        if (d->found > d->expected && d->found <= len && d->found - d->expected < sizeof found) {
            (void)memcpy(found, text + d->expected, (size_t)(d->found - d->expected));
            found[d->found - d->expected] = '\0';
        }
        mexErrMsgIdAndTxt(id, "%s (key %s, line %u)", d->reason, found, (unsigned)d->index);
    }
    mexErrMsgIdAndTxt(id, "%s: %s", found, d->reason);
}

static const char *text_arg(const mxArray *a, const char *what)
{
    const char *t = mxIsChar(a) ? mxArrayToString(a) : NULL;
    if (t == NULL) {
        char msg[96];
        (void)snprintf(msg, sizeof msg, "%s must be a char vector", what);
        invalid(msg);
        return "";
    }
    return t;
}

static double real_arg(const mxArray *a, const char *what)
{
    if (!is_real(a) || mxGetNumberOfElements(a) != 1U) {
        char msg[96];
        (void)snprintf(msg, sizeof msg, "%s must be a real scalar", what);
        invalid(msg);
    }
    return mxGetScalar(a);
}

static void need_args(int nrhs, int lo, int hi)
{
    if (nrhs < lo || nrhs > hi) {
        invalid("wrong number of arguments for the settings call");
    }
}

static void run_with(void *block, mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    const char *fname = text_arg(prhs[3], "function name");
    const rmx_with_entry *w = NULL;
    for (size_t i = 0; i < RMX_WITH_COUNT; i++) {
        if (strcmp(rmx_with_table[i].name, fname) == 0) {
            w = &rmx_with_table[i];
        }
    }
    if (w == NULL) {
        invalid("this function takes no settings");
        return;
    }
    need_args(nrhs, 4 + (int)w->nin, 4 + (int)w->nin);
    const mxArray *a0 = prhs[4];
    const mxArray *a1 = w->nin == 2U ? prhs[5] : prhs[4];
    if (!is_real(a0) || !is_real(a1)) {
        invalid("arguments must be real numeric arrays");
        return;
    }
    const size_t n0 = mxGetNumberOfElements(a0);
    const size_t n1 = mxGetNumberOfElements(a1);
    if (n0 != 1U && n1 != 1U && !same_shape(a0, a1)) {
        invalid("array arguments must have the same size");
        return;
    }
    const mxArray *shape = n0 != 1U || w->nin == 1U ? a0 : a1;
    const size_t n = mxGetNumberOfElements(shape);
    mxArray *res = make_array(shape);
    for (size_t i = 0; i < n; i++) {
        rm_cosmo_error_detail d;
        (void)memset(&d, 0, sizeof d);
        const double x = mxGetPr(a0)[n0 == 1U ? 0U : i];
        const double y = mxGetPr(a1)[n1 == 1U ? 0U : i];
        double r = 0.0;
        const int32_t st = w->nin == 1U ? w->f1(block, x, &r, &d) : w->f2(block, x, y, &r, &d);
        if (st != 0) {
            fail(st, &d);
        }
        mxGetPr(res)[i] = r;
    }
    plhs[0] = res;
}

static void run_info(mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    need_args(nrhs, 3, 3);
    const double raw = real_arg(prhs[2], "index");
    rm_cosmo_key_info k;
    rm_cosmo_error_detail d;
    (void)memset(&k, 0, sizeof k);
    (void)memset(&d, 0, sizeof d);
    const int32_t st = raw < 0.0 ? RM_COSMO_INVALID_INPUT : rm_cosmo_settings_info((size_t)raw, &k, &d);
    if (st != 0) {
        invalid("index: out of range");
    }
    const char *fields[] = {"key", "unit", "default_name", "citation", "locator", "text",
                            "has_default", "default_value", "min", "max", "min_open"};
    plhs[0] = mxCreateStructMatrix(1, 1, 11, fields);
    mxSetFieldByNumber(plhs[0], 0, 0, mxCreateString(k.key));
    mxSetFieldByNumber(plhs[0], 0, 1, mxCreateString(k.unit));
    mxSetFieldByNumber(plhs[0], 0, 2, mxCreateString(k.default_name));
    mxSetFieldByNumber(plhs[0], 0, 3, mxCreateString(k.citation));
    mxSetFieldByNumber(plhs[0], 0, 4, mxCreateString(k.locator));
    mxSetFieldByNumber(plhs[0], 0, 5, mxCreateString(k.text));
    mxSetFieldByNumber(plhs[0], 0, 6, mxCreateDoubleScalar((double)k.has_default));
    mxSetFieldByNumber(plhs[0], 0, 7, mxCreateDoubleScalar(k.default_value));
    mxSetFieldByNumber(plhs[0], 0, 8, mxCreateDoubleScalar(k.min));
    mxSetFieldByNumber(plhs[0], 0, 9, mxCreateDoubleScalar(k.max));
    mxSetFieldByNumber(plhs[0], 0, 10, mxCreateDoubleScalar((double)k.min_open));
}

static mxArray *block_out(const void *block, size_t size)
{
    mxArray *out = mxCreateNumericMatrix(1, (mwSize)size, mxUINT8_CLASS, mxREAL);
    (void)memcpy(mxGetData(out), block, size);
    return out;
}

/* Edit ops: they change the block and give it back. */
static void run_edit(const char *op, void *block, const mxArray *prhs[], int nrhs)
{
    rm_cosmo_error_detail d;
    (void)memset(&d, 0, sizeof d);
    int32_t st = 0;
    const char *text = NULL;
    const char *key = NULL;
    if (strcmp(op, "set") == 0 || strcmp(op, "set_with_sd") == 0) {
        need_args(nrhs, 5, 6);
        key = text_arg(prhs[3], "key");
        const double v = real_arg(prhs[4], "value");
        st = nrhs == 6 ? rm_cosmo_settings_set_with_sd(block, key, v, real_arg(prhs[5], "std_dev"), &d)
                       : rm_cosmo_settings_set(block, key, v, &d);
    } else if (strcmp(op, "set_named") == 0) {
        need_args(nrhs, 5, 5);
        key = text_arg(prhs[3], "key");
        text = text_arg(prhs[4], "name");
        st = rm_cosmo_settings_set_named(block, key, text, &d);
    } else if (strcmp(op, "apply_env_var") == 0) {
        need_args(nrhs, 5, 5);
        key = text_arg(prhs[3], "name");
        text = text_arg(prhs[4], "value");
        int32_t applied = 0;
        st = rm_cosmo_settings_apply_env_var(block, key, text, &applied, &d);
    } else {
        need_args(nrhs, 4, 4);
        text = text_arg(prhs[3], "text");
        size_t applied = 0U;
        st = strcmp(op, "apply_yaml") == 0 ? rm_cosmo_settings_apply_yaml(block, text, &applied, &d)
                                           : rm_cosmo_settings_apply_env_text(block, text, &applied, &d);
    }
    if (st != 0) {
        fail_config(st, &d, text, key == NULL ? "" : key);
    }
}

static int is_edit_op(const char *op)
{
    static const char *const edits[] = {"set", "set_with_sd", "set_named",
                                        "apply_yaml", "apply_env_text", "apply_env_var"};
    for (size_t i = 0; i < sizeof edits / sizeof edits[0]; i++) {
        if (strcmp(op, edits[i]) == 0) {
            return 1;
        }
    }
    return 0;
}

static void run_query(const char *op, void *block, mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    rm_cosmo_error_detail d;
    (void)memset(&d, 0, sizeof d);
    if (strcmp(op, "get") == 0) {
        need_args(nrhs, 4, 4);
        const char *key = text_arg(prhs[3], "key");
        double v = 0.0;
        const int32_t st = rm_cosmo_settings_get(block, key, &v, &d);
        if (st != 0) {
            fail_config(st, &d, NULL, key);
        }
        plhs[0] = mxCreateDoubleScalar(v);
    } else if (strcmp(op, "yaml") == 0) {
        char *buf = mxCalloc(RMX_YAML_CAPACITY, 1U);
        size_t needed = 0U;
        const int32_t st = rm_cosmo_settings_yaml(block, buf, RMX_YAML_CAPACITY, &needed, &d);
        if (st != 0 || needed >= RMX_YAML_CAPACITY) {
            fail_config(st != 0 ? st : RM_COSMO_INVALID_INPUT, &d, NULL, "yaml");
        }
        plhs[0] = mxCreateString(buf);
    } else {
        uint64_t fp = 0U;
        char hex[24];
        const int32_t st = rm_cosmo_settings_fingerprint(block, &fp, &d);
        if (st != 0) {
            fail_config(st, &d, NULL, "fingerprint");
        }
        (void)snprintf(hex, sizeof hex, "%08lx%08lx", (unsigned long)(fp >> 32U),
                       (unsigned long)(fp & 0xFFFFFFFFU));
        plhs[0] = mxCreateString(hex);
    }
}

static void *load_block(const char *op, const mxArray *prhs[], int nrhs, size_t size)
{
    void *block = mxCalloc(size, 1U);
    if (strcmp(op, "default") == 0) {
        if (rm_cosmo_settings_default(block) != 0) {
            invalid("settings: default failed");
        }
        return block;
    }
    if (nrhs < 3 || mxGetClassID(prhs[2]) != mxUINT8_CLASS || mxGetNumberOfElements(prhs[2]) != size) {
        invalid("settings: not a settings value");
        return block;
    }
    (void)memcpy(block, mxGetData(prhs[2]), size);
    return block;
}

static mxArray *settings_cosmology(void *block)
{
    rm_cosmo_params p;
    rm_cosmo_error_detail d;
    (void)memset(&d, 0, sizeof d);
    const int32_t st = rm_cosmo_settings_cosmology(block, &p, &d);
    if (st != 0) {
        fail(st, &d);
    }
    static const char *const fields[RMX_PARAM_COUNT] = {
        "h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "kind", "dark_energy",
    };
    const double values[RMX_PARAM_COUNT] = {
        p.h0, p.om0, p.ode0, p.t_cmb0, p.n_eff, p.w0, p.wa, (double)p.kind, (double)p.dark_energy,
    };
    mxArray *out = mxCreateStructMatrix(1U, 1U, (int)RMX_PARAM_COUNT, fields);
    for (size_t i = 0; i < RMX_PARAM_COUNT; i++) {
        mxSetField(out, 0U, fields[i], mxCreateDoubleScalar(values[i]));
    }
    return out;
}

static void run_settings(mxArray *plhs[], const mxArray *prhs[], int nrhs)
{
    char op[48];
    if (nrhs < 2 || mxGetString(prhs[1], op, sizeof op) != 0) {
        invalid("the settings call needs an operation name");
        return;
    }
    const size_t size = rm_cosmo_settings_size();
    if (rm_cosmo_settings_align() > RMX_BLOCK_ALIGN) {
        invalid("the settings record needs more alignment than the gateway gives");
    }
    if (strcmp(op, "info_count") == 0) {
        plhs[0] = mxCreateDoubleScalar((double)rm_cosmo_settings_info_count());
        return;
    }
    if (strcmp(op, "info") == 0) {
        run_info(plhs, prhs, nrhs);
        return;
    }
    void *block = load_block(op, prhs, nrhs, size);
    if (strcmp(op, "default") == 0) {
        plhs[0] = block_out(block, size);
    } else if (strcmp(op, "get") == 0 || strcmp(op, "yaml") == 0 ||
               strcmp(op, "fingerprint") == 0) {
        run_query(op, block, plhs, prhs, nrhs);
    } else if (strcmp(op, "cosmology") == 0) {
        need_args(nrhs, 3, 3);
        plhs[0] = settings_cosmology(block);
    } else if (strcmp(op, "validate") == 0) {
        rm_cosmo_error_detail d;
        (void)memset(&d, 0, sizeof d);
        const int32_t st = rm_cosmo_settings_validate(block, &d);
        if (st != 0) {
            fail_config(st, &d, NULL, "");
        }
        plhs[0] = block_out(block, size);
    } else if (strcmp(op, "call") == 0) {
        need_args(nrhs, 5, 6);
        run_with(block, plhs, prhs, nrhs);
    } else if (is_edit_op(op) != 0) {
        run_edit(op, block, prhs, nrhs);
        plhs[0] = block_out(block, size);
    } else {
        invalid("unknown settings operation");
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[96];
    if (nrhs < 1 || mxGetString(prhs[0], name, sizeof name) != 0) {
        invalid("the first argument must be a function name");
        return;
    }
    if (nlhs > 1) {
        invalid("at most one output");
    }
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        command(name, plhs);
        return;
    }
    if (strcmp(name, "settings") == 0) {
        run_settings(plhs, prhs, nrhs);
        return;
    }
    if (run_extra(name, plhs, prhs, nrhs) != 0) {
        return;
    }
    const rmx_entry *e = lookup(name);
    if (e == NULL) {
        invalid("unknown function name");
        return;
    }
    const int extra = e->ucall != NULL && nrhs == (int)(RMX_FIRST_ARG + e->nargs) + 1;
    if (nrhs != (int)(RMX_FIRST_ARG + e->nargs) && !extra) {
        invalid("wrong number of arguments");
    }
    check_params(prhs[2]);
    run(e, plhs, prhs, nrhs);
}
