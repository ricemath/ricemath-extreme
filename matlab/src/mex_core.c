/* The MEX gateway over the ricemath-extreme C library. One translation unit.
 * Call: ricemath_extreme_mex('version'), ricemath_extreme_mex('functions'), or
 * ricemath_extreme_mex(name, a1, a2, ...) with real arrays of one class (double or single). */
#include <math.h>
#include <stdint.h>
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

/* Build the err struct of the two-output form: status, field, reason and the set numbers. */
static mxArray *error_struct(int32_t status, const rm_extreme_error_detail *detail)
{
    const char *keys[9] = {"status", "field", "reason"};
    int n = 3;
    mxArray *e;
    int k = 3;
    if (status >= 256) {
        keys[n++] = "position";
    }
    if ((detail->set & RM_EXTREME_DETAIL_EXPECTED) != 0u) {
        keys[n++] = "expected";
    }
    if ((detail->set & RM_EXTREME_DETAIL_FOUND) != 0u) {
        keys[n++] = "found";
    }
    if ((detail->set & RM_EXTREME_DETAIL_INDEX) != 0u) {
        keys[n++] = "index";
    }
    if ((detail->set & RM_EXTREME_DETAIL_EXPECTED_VALUE) != 0u) {
        keys[n++] = "expected_value";
    }
    if ((detail->set & RM_EXTREME_DETAIL_FOUND_VALUE) != 0u) {
        keys[n++] = "found_value";
    }
    e = mxCreateStructMatrix(1, 1, n, keys);
    mxSetFieldByNumber(e, 0, 0, mxCreateDoubleScalar((double)status));
    mxSetFieldByNumber(e, 0, 1, mxCreateString(detail->field));
    mxSetFieldByNumber(e, 0, 2, mxCreateString(detail->reason));
    if (status >= 256) {
        mxSetFieldByNumber(e, 0, k++, mxCreateDoubleScalar((double)((status >> 8) - 1)));
    }
    if ((detail->set & RM_EXTREME_DETAIL_EXPECTED) != 0u) {
        mxSetFieldByNumber(e, 0, k++, mxCreateDoubleScalar((double)detail->expected));
    }
    if ((detail->set & RM_EXTREME_DETAIL_FOUND) != 0u) {
        mxSetFieldByNumber(e, 0, k++, mxCreateDoubleScalar((double)detail->found));
    }
    if ((detail->set & RM_EXTREME_DETAIL_INDEX) != 0u) {
        mxSetFieldByNumber(e, 0, k++, mxCreateDoubleScalar((double)detail->index));
    }
    if ((detail->set & RM_EXTREME_DETAIL_EXPECTED_VALUE) != 0u) {
        mxSetFieldByNumber(e, 0, k++, mxCreateDoubleScalar(detail->expected_value));
    }
    if ((detail->set & RM_EXTREME_DETAIL_FOUND_VALUE) != 0u) {
        mxSetFieldByNumber(e, 0, k, mxCreateDoubleScalar(detail->found_value));
    }
    return e;
}

static int same_dims(const mxArray *a, const mxArray *b)
{
    if (mxGetNumberOfDimensions(a) != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b),
                  (size_t)mxGetNumberOfDimensions(a) * sizeof(mwSize)) == 0;
}

static void check_slice_arg(const mxArray *a, int kind, size_t count)
{
    if (kind == 1 || kind == 9) {
        if (mxGetNumberOfDimensions(a) != 2 ||
            (count != 0 && mxGetM(a) != 1 && mxGetN(a) != 1) ||
            (kind == 9 && count != 9)) {
            mexErrMsgIdAndTxt(RM_ID_ARGS, "expected a vector (cov requires 9 elements)");
        }
    } else if (count != 1) {
        mexErrMsgIdAndTxt(RM_ID_ARGS, "slice calls require scalar parameters");
    } else if (kind == 2) {
        double v = mxGetScalar(a);
        if (!isfinite(v) || v < 0 || v >= 2.0 * (double)(SIZE_MAX / 2 + 1) || floor(v) != v) {
            mexErrMsgIdAndTxt(RM_ID_ARGS, "count must be a whole size_t value");
        }
    }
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
        if (mxIsSparse(a) || mxIsComplex(a) || !(args->single ? mxIsSingle(a) : mxIsDouble(a))) {
            mexErrMsgIdAndTxt(RM_ID_ARGS, "inputs must be real and all double or all single");
        }
        args->count[j] = mxGetNumberOfElements(a);
        args->data[j] = mxGetData(a);
        if (entry->slice >= 0) {
            check_slice_arg(a, entry->kinds[j], args->count[j]);
            continue;
        }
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
    args->n = entry->slice >= 0 ? 1 : mxGetNumberOfElements(shape);
}

static mxArray *make_array(const rm_mex_args *args)
{
    return mxCreateNumericArray(args->ndims, args->dims,
                                args->single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
}

/* Unnamed results share one array; named fields each have their own array. */
static void *output_data(const rm_mex_entry *entry, mxArray *out[], int field)
{
    return mxGetData(out[entry->fields[0] == NULL ? 0 : field]);
}

static int32_t run_f64(const rm_mex_entry *entry, const rm_mex_args *args, mxArray *out[],
                       rm_extreme_error_detail *detail)
{
    double in[RM_MEX_MAX_IN] = {0};
    double res[RM_MEX_MAX_OUT];
    size_t len = entry->slice >= 0 ? args->count[entry->slice] : 0;
    const double *slice = len > 0 ? (const double *)args->data[entry->slice] : in;
    for (size_t i = 0; i < args->n; i++) {
        for (int j = 0; j < args->nin; j++) {
            if (j == entry->slice) {
                continue;
            }
            const double *p = (const double *)args->data[j];
            in[j] = p[args->count[j] == 1 ? 0 : i];
        }
        int32_t st = entry->f64(in, slice, len, res, detail);
        if (st != 0) {
            return st;
        }
        for (int k = 0; k < entry->nout; k++) {
            double *dest = (double *)output_data(entry, out, k);
            if (entry->slice >= 0 && entry->fields[0] == NULL) {
                dest[k] = res[k];
            } else {
                dest[i] = res[k];
            }
        }
    }
    return 0;
}

static int32_t run_f32(const rm_mex_entry *entry, const rm_mex_args *args, mxArray *out[],
                       rm_extreme_error_detail *detail)
{
    float in[RM_MEX_MAX_IN] = {0};
    float res[RM_MEX_MAX_OUT];
    size_t len = entry->slice >= 0 ? args->count[entry->slice] : 0;
    const float *slice = len > 0 ? (const float *)args->data[entry->slice] : in;
    for (size_t i = 0; i < args->n; i++) {
        for (int j = 0; j < args->nin; j++) {
            if (j == entry->slice) {
                continue;
            }
            const float *p = (const float *)args->data[j];
            in[j] = p[args->count[j] == 1 ? 0 : i];
        }
        int32_t st = entry->f32(in, slice, len, res, detail);
        if (st != 0) {
            return st;
        }
        for (int k = 0; k < entry->nout; k++) {
            float *dest = (float *)output_data(entry, out, k);
            if (entry->slice >= 0 && entry->fields[0] == NULL) {
                dest[k] = res[k];
            } else {
                dest[i] = res[k];
            }
        }
    }
    return 0;
}

static void call_entry(const rm_mex_entry *entry, int nlhs, int nrhs, const mxArray *prhs[],
                       mxArray *plhs[])
{
    rm_mex_args args;
    rm_extreme_error_detail detail;
    mxArray *arrays[RM_MEX_MAX_OUT] = {NULL};
    int32_t status;
    read_args(entry, nrhs, prhs, &args);
    memset(&detail, 0, sizeof detail);
    int narrays = entry->slice >= 0 && entry->fields[0] == NULL ? 1 : entry->nout;
    for (int k = 0; k < narrays; k++) {
        arrays[k] = entry->slice >= 0
            ? mxCreateNumericMatrix((mwSize)(narrays == 1 ? entry->nout : 1), 1,
                                    args.single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL)
            : make_array(&args);
    }
<<<<<<< HEAD
    status = args.single ? run_f32(entry, &args, arrays, &detail)
                         : run_f64(entry, &args, arrays, &detail);
    if (status != 0) {
=======
    status = args.single ? run_f32(entry, &args, out32, &detail)
                         : run_f64(entry, &args, out64, &detail);
    if (status != 0 && nlhs < 2) {
>>>>>>> origin/dev-001
        fail(status, &detail);
    }
    if (status != 0) {
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        plhs[1] = error_struct(status, &detail);
        return;
    }
    if (nlhs > 1) {
        plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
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
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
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
        call_entry(find_entry(name), nlhs, nrhs, prhs, plhs);
    } else {
        mexErrMsgIdAndTxt(RM_ID_ARGS, "unknown function or missing inputs: %s", name);
    }
}
