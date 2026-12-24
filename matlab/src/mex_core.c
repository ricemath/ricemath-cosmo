/* MEX gateway over the ricemath cosmology C library: one translation unit. */
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_cosmo_mex_table.h"

#define RMX_MAX_ARGS 2U
#define RMX_PARAM_COUNT 9U
#define RMX_MAX_OUT 8U
#define RMX_FIRST_ARG 3U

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
        double a[RMX_MAX_ARGS] = {0.0, 0.0};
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
    plhs[0] = mxCreateCellMatrix(1, RMX_COUNT);
    for (size_t i = 0; i < RMX_COUNT; i++) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rmx_table[i].name));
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
