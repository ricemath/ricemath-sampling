/* MEX gateway over the C library: one translation unit, dispatch by name.
 * Commands: ('version'), ('functions'),
 * ('call', name, single_flag, words, arg1, ..., argn) with real double arguments. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_sampling.h"

#define RMX_MAX_ARGS 8
#define RMX_TWO_POW_64 18446744073709551616.0

typedef int32_t (*rmx_call)(const double *a, rm_sampling_next_u64 nx, void *ctx, void *out,
                            rm_sampling_error_detail *dt);

typedef struct rmx_entry {
    const char *name;
    int nargs;
    const char *kinds; /* r real, u unsigned integer */
    char out;          /* r real, i int32, u uint64 */
    rmx_call f64;
    rmx_call f32;
} rmx_entry;

typedef struct rmx_words {
    const uint64_t *data;
    size_t count;
    size_t pos;
    int dry;
} rmx_words;

#include "ricemath_sampling_mex_table.h"

static uint64_t rmx_next(void *ctx)
{
    rmx_words *src = (rmx_words *)ctx;
    if (src->pos < src->count) {
        const uint64_t word = src->data[src->pos];
        src->pos++;
        return word;
    }
    src->dry = 1;
    return UINT64_C(1) << 63;
}

static void rmx_fail(const char *kind, const char *text)
{
    char id[96];
    (void)snprintf(id, sizeof id, "ricemath:sampling:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static const rmx_entry *rmx_find(const char *name)
{
    for (size_t i = 0; i < RMX_COUNT; i++) {
        if (strcmp(rmx_table[i].name, name) == 0) {
            return &rmx_table[i];
        }
    }
    rmx_fail("unknown_function", "no such function in the gateway");
    return &rmx_table[0]; /* not reached: rmx_fail does not return */
}

static int rmx_same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    if (nd != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b), (size_t)nd * sizeof(mwSize)) == 0;
}

/* The array whose shape the result takes, or NULL for a scalar result. */
static const mxArray *rmx_shape(int nargs, const mxArray *const *args)
{
    const mxArray *shape = NULL;
    for (int i = 0; i < nargs; i++) {
        if (!mxIsDouble(args[i]) || mxIsComplex(args[i])) {
            rmx_fail("invalid_input", "arguments must be real numeric arrays");
        }
        if (mxGetNumberOfElements(args[i]) == 1) {
            continue;
        }
        if (shape != NULL && !rmx_same_dims(shape, args[i])) {
            rmx_fail("invalid_input", "array arguments must have one common size");
        }
        if (shape == NULL) {
            shape = args[i];
        }
    }
    return shape;
}

static double rmx_value(const mxArray *arg, size_t i, char kind)
{
    const double *data = mxGetPr(arg);
    const double v = data[mxGetNumberOfElements(arg) == 1 ? 0 : i];
    if (kind == 'u' && !(v >= 0.0 && v < RMX_TWO_POW_64 && floor(v) == v)) {
        rmx_fail("invalid_input", "integer argument must be a whole number from 0 below 2^64");
    }
    return v;
}

static void rmx_throw(int32_t status, const rm_sampling_error_detail *detail)
{
    char text[200];
    const char *kind = rm_sampling_error_kind_name(status);
    if (detail->reason[0] != '\0') {
        (void)snprintf(text, sizeof text, "%s (%s)", detail->reason, detail->field);
    } else {
        (void)snprintf(text, sizeof text, "%s", kind);
    }
    rmx_fail(kind, text);
}

static mxArray *rmx_output(const rmx_entry *e, int single, const mxArray *shape)
{
    mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const mwSize one[2] = {1, 1};
    if (e->out == 'i') {
        cls = mxINT32_CLASS;
    } else if (e->out == 'u') {
        cls = mxUINT64_CLASS;
    }
    if (shape == NULL) {
        return mxCreateNumericArray(2, one, cls, mxREAL);
    }
    return mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), cls,
                                mxREAL);
}

static void rmx_run(mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nrhs < 4 || mxGetString(prhs[1], name, sizeof name) != 0) {
        rmx_fail("invalid_input", "call needs a name, a precision flag and the words");
    }
    const rmx_entry *e = rmx_find(name);
    if (nrhs != 4 + e->nargs || e->nargs > RMX_MAX_ARGS) {
        rmx_fail("invalid_input", "wrong number of arguments");
    }
    if (!mxIsUint64(prhs[3])) {
        rmx_fail("words", "words must be a uint64 array");
    }
    const mxArray *const *args = &prhs[4];
    const mxArray *shape = rmx_shape(e->nargs, args);
    const int single_in = mxGetScalar(prhs[2]) != 0.0;
    const int single = single_in && e->out == 'r';
    mxArray *result = rmx_output(e, single, shape);
    const size_t count = mxGetNumberOfElements(result);
    const size_t size = e->out == 'i' ? sizeof(int32_t) : (single ? sizeof(float) : sizeof(double));
    const rmx_call call = (single_in && e->f32 != NULL) ? e->f32 : e->f64;
    rmx_words src = {(const uint64_t *)mxGetData(prhs[3]), mxGetNumberOfElements(prhs[3]), 0, 0};
    for (size_t i = 0; i < count; i++) {
        double a[RMX_MAX_ARGS] = {0.0};
        for (int k = 0; k < e->nargs; k++) {
            a[k] = rmx_value(args[k], i, e->kinds[k]);
        }
        rm_sampling_error_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        char *slot = (char *)mxGetData(result) + i * size;
        const int32_t status = call(a, rmx_next, &src, slot, &detail);
        if (src.dry != 0) {
            rmx_fail("words", "the words of the random source are exhausted");
        }
        if (status != 0) {
            rmx_throw(status, &detail);
        }
    }
    plhs[0] = result;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[16];
    (void)nlhs;
    if (nrhs < 1 || mxGetString(prhs[0], command, sizeof command) != 0) {
        rmx_fail("invalid_input", "the first argument is a command name");
    }
    if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(rm_sampling_version());
    } else if (strcmp(command, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, RMX_COUNT);
        for (size_t i = 0; i < RMX_COUNT; i++) {
            mxSetCell(plhs[0], i, mxCreateString(rmx_table[i].name));
        }
    } else if (strcmp(command, "call") == 0) {
        rmx_run(plhs, nrhs, prhs);
    } else {
        rmx_fail("invalid_input", "unknown command");
    }
}
