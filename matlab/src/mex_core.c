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
