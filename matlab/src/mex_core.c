/* The MEX gateway over the ricemath-extreme C library. One translation unit.
 * Call: ricemath_extreme_mex('version'), ricemath_extreme_mex('functions'), or
 * ricemath_extreme_mex(name, a1, a2, ...) with real arrays of one class (double or single). */
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_extreme.h"
#include "ricemath_extreme_mex_table.h"

#define RM_ID_ARGS "ricemath:extreme:invalid_input"

typedef struct {
    int single;
    int nin;
    size_t n;
    const mwSize *dims;
    mwSize ndims;
    const void *data[RM_MEX_MAX_IN];
    size_t count[RM_MEX_MAX_IN];
} rm_mex_args;

static const rm_mex_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < (size_t)RM_MEX_COUNT; i++) {
        if (strcmp(rm_mex_table[i].name, name) == 0) {
            return &rm_mex_table[i];
        }
    }
    return NULL;
}

static void fail(int32_t status, const rm_extreme_error_detail *detail)
{
    char id[96];
    (void)snprintf(id, sizeof id, "ricemath:extreme:%s", rm_extreme_error_kind_name(status));
    mexErrMsgIdAndTxt(id, "%s: %s", detail->field, detail->reason);
}

static int same_dims(const mxArray *a, const mxArray *b)
{
    if (mxGetNumberOfDimensions(a) != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b),
                  (size_t)mxGetNumberOfDimensions(a) * sizeof(mwSize)) == 0;
}

/* Check the arguments and fill args: class, broadcast shape, data pointers. */
static void read_args(const rm_mex_entry *entry, int nrhs, const mxArray *prhs[], rm_mex_args *args)
{
    const mxArray *shape = NULL;
    if (nrhs - 1 != entry->nin) {
        mexErrMsgIdAndTxt(RM_ID_ARGS, "%s expects %d inputs", entry->name, entry->nin);
    }
    args->single = mxIsSingle(prhs[1]) ? 1 : 0;
    args->nin = entry->nin;
    for (int j = 0; j < entry->nin; j++) {
        const mxArray *a = prhs[j + 1];
        if (mxIsComplex(a) || !(args->single ? mxIsSingle(a) : mxIsDouble(a))) {
            mexErrMsgIdAndTxt(RM_ID_ARGS, "inputs must be real and all double or all single");
        }
        args->count[j] = mxGetNumberOfElements(a);
        args->data[j] = mxGetData(a);
        if (args->count[j] == 1) {
            continue;
        }
        if (shape != NULL && !same_dims(shape, a)) {
            mexErrMsgIdAndTxt(RM_ID_ARGS, "input sizes do not broadcast");
        }
        shape = a;
    }
    shape = shape != NULL ? shape : prhs[1];
    args->dims = mxGetDimensions(shape);
    args->ndims = mxGetNumberOfDimensions(shape);
    args->n = mxGetNumberOfElements(shape);
}

static mxArray *make_array(const rm_mex_args *args)
{
    return mxCreateNumericArray(args->ndims, args->dims,
                                args->single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
}

static int32_t run_f64(const rm_mex_entry *entry, const rm_mex_args *args, double *out[],
                       rm_extreme_error_detail *detail)
{
    double in[RM_MEX_MAX_IN];
    double res[RM_MEX_MAX_OUT];
    for (size_t i = 0; i < args->n; i++) {
        for (int j = 0; j < args->nin; j++) {
            const double *p = (const double *)args->data[j];
            in[j] = p[args->count[j] == 1 ? 0 : i];
        }
        int32_t st = entry->f64(in, res, detail);
        if (st != 0) {
            return st;
        }
        for (int k = 0; k < entry->nout; k++) {
            out[k][i] = res[k];
        }
    }
    return 0;
}

static int32_t run_f32(const rm_mex_entry *entry, const rm_mex_args *args, float *out[],
                       rm_extreme_error_detail *detail)
{
    float in[RM_MEX_MAX_IN];
    float res[RM_MEX_MAX_OUT];
    for (size_t i = 0; i < args->n; i++) {
        for (int j = 0; j < args->nin; j++) {
            const float *p = (const float *)args->data[j];
            in[j] = p[args->count[j] == 1 ? 0 : i];
        }
        int32_t st = entry->f32(in, res, detail);
        if (st != 0) {
            return st;
        }
        for (int k = 0; k < entry->nout; k++) {
            out[k][i] = res[k];
        }
    }
    return 0;
}

static void call_entry(const rm_mex_entry *entry, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    rm_mex_args args;
    rm_extreme_error_detail detail;
    mxArray *arrays[RM_MEX_MAX_OUT] = {NULL};
    double *out64[RM_MEX_MAX_OUT];
    float *out32[RM_MEX_MAX_OUT];
    int32_t status;
    read_args(entry, nrhs, prhs, &args);
    memset(&detail, 0, sizeof detail);
    for (int k = 0; k < entry->nout; k++) {
        arrays[k] = make_array(&args);
        out64[k] = (double *)mxGetData(arrays[k]);
        out32[k] = (float *)mxGetData(arrays[k]);
    }
    status = args.single ? run_f32(entry, &args, out32, &detail)
                         : run_f64(entry, &args, out64, &detail);
    if (status != 0) {
        fail(status, &detail);
    }
    if (entry->fields[0] == NULL) {
        plhs[0] = arrays[0];
        return;
    }
    const char *keys[RM_MEX_MAX_OUT];
    for (int k = 0; k < entry->nout; k++) {
        keys[k] = entry->fields[k];
    }
    plhs[0] = mxCreateStructMatrix(1, 1, entry->nout, keys);
    for (int k = 0; k < entry->nout; k++) {
        mxSetFieldByNumber(plhs[0], 0, k, arrays[k]);
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt(RM_ID_ARGS, "usage: ricemath_extreme_mex(name, inputs...)");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_extreme_version());
    } else if (strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RM_MEX_COUNT);
        for (size_t i = 0; i < (size_t)RM_MEX_COUNT; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_mex_table[i].name));
        }
    } else if (find_entry(name) != NULL && nrhs > 1) {
        call_entry(find_entry(name), nrhs, prhs, plhs);
    } else {
        mexErrMsgIdAndTxt(RM_ID_ARGS, "unknown function or missing inputs: %s", name);
    }
}
