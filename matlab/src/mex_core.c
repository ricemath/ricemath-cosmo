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
    (void)snprintf(id, sizeof id, "ricemath:cosmo:%s", rm_cosmo_error_kind_name(status));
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

static void run(const rmx_entry *e, mxArray *plhs[], const mxArray *prhs[])
{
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
    if (nrhs != (int)(RMX_FIRST_ARG + e->nargs)) {
        invalid("wrong number of arguments");
    }
    check_params(prhs[2]);
    run(e, plhs, prhs);
}
