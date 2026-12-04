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
#define RMX_SIZE_CLASS (sizeof(size_t) == sizeof(uint64_t) ? mxUINT64_CLASS : mxUINT32_CLASS)
#define RMX_TWO_POW_64 18446744073709551616.0

typedef union rmx_arg { double r; uint64_t u; } rmx_arg;

typedef int32_t (*rmx_call)(const rmx_arg *a, rm_sampling_next_u64 nx, void *ctx, void *out,
                            rm_sampling_error_detail *dt);

typedef struct rmx_entry {
    const char *name;
    const char *kinds; /* r real, u unsigned integer */
    rmx_call f64;
    rmx_call f32;
    int nargs;
    char out;          /* r real, i int32, u uint64 */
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
        if ((!mxIsNumeric(args[i]) && !mxIsLogical(args[i])) || mxIsComplex(args[i]) || mxIsSparse(args[i])) {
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

static rmx_arg rmx_value(const mxArray *arg, size_t i, char kind)
{
    rmx_arg value;
    const size_t at = mxGetNumberOfElements(arg) == 1 ? 0 : i;
    mxArray *converted = NULL;
    mxArray *input = mxDuplicateArray(arg);
    if (mexCallMATLAB(1, &converted, 1, &input, "double") != 0) {
        rmx_fail("invalid_input", "cannot convert numeric argument");
    }
    const double v = mxGetPr(converted)[at];
    if (kind == 'u') {
        if (mxIsUint64(arg)) { value.u = ((const uint64_t *)mxGetData(arg))[at]; }
        else {
            if (!(v >= 0.0 && v < RMX_TWO_POW_64 && floor(v) == v)) {
                rmx_fail("invalid_input", "integer argument must be a whole number from 0 below 2^64");
            }
            value.u = mxIsInt64(arg) ? (uint64_t)((const int64_t *)mxGetData(arg))[at] : (uint64_t)v;
        }
    } else { value.r = v; }
    mxDestroyArray(input);
    mxDestroyArray(converted);
    return value;
}

static mxArray *rmx_detail(int32_t status, const rm_sampling_error_detail *dt)
{
    if (status == 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
    const char *fields[] = {"status", "kind_name", "argument_position", "set", "field", "reason"};
    mxArray *out = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(out, 0, "status", mxCreateDoubleScalar(status));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_sampling_error_kind_name(status)));
    mxSetField(out, 0, "argument_position", mxCreateDoubleScalar((double)((status >> 8) - 1)));
    mxArray *set = mxCreateNumericMatrix(1, 1, mxUINT32_CLASS, mxREAL);
    *(uint32_t *)mxGetData(set) = dt->set;
    mxSetField(out, 0, "set", set);
    mxSetField(out, 0, "field", mxCreateString(dt->field));
    mxSetField(out, 0, "reason", mxCreateString(dt->reason));
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t ints[] = {dt->expected, dt->found, dt->index};
    const double reals[] = {dt->expected_value, dt->found_value};
    for (unsigned int k = 0; k < 5; k++) {
        if ((dt->set & (1U << k)) != 0) {
            mxArray *v = mxCreateNumericMatrix(1, 1, k < 3 ? mxUINT64_CLASS : mxDOUBLE_CLASS, mxREAL);
            if (k < 3) { *(uint64_t *)mxGetData(v) = ints[k]; }
            else { *(double *)mxGetData(v) = reals[k - 3]; }
            (void)mxAddField(out, numbers[k]);
            mxSetField(out, 0, numbers[k], v);
        }
    }
    return out;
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
    const size_t size = mxGetElementSize(result);
    const rmx_call call = (single_in && e->f32 != NULL) ? e->f32 : e->f64;
    rmx_words src = {(const uint64_t *)mxGetData(prhs[3]), mxGetNumberOfElements(prhs[3]), 0, 0};
    for (size_t i = 0; i < count; i++) {
        rmx_arg a[RMX_MAX_ARGS] = {{0.0}};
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
            mxDestroyArray(result);
            plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
            plhs[1] = rmx_detail(status, &detail);
            return;
        }
    }
    plhs[0] = result;
    plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
}

/* A separate path keeps uint64 inputs exact and slices independent of broadcasting. */
static size_t rmx_product(size_t a, size_t b)
{
    if (b != 0 && a > SIZE_MAX / b) {
        rmx_fail("invalid_input", "buffer length overflow");
    }
    return a * b;
}
static size_t rmx_grid(uint32_t k, size_t d)
{
    size_t cells = 1;
    if (k == 0 || d == 0) { return 0; }
    if (k > 1 && d >= 32) {
        rmx_fail("invalid_input", "grid dimensions must be positive and k^d below 2^32");
    }
    if (k == 1) { return d; }
    for (size_t j = 0; j < d; j++) {
        cells = rmx_product(cells, k);
        if (cells >= UINT64_C(4294967296)) {
            rmx_fail("invalid_input", "k^d must be below 2^32");
        }
    }
    return rmx_product(cells, d);
}
static mxArray *rmx_buffer(size_t count, mxClassID cls)
{
    /* Allocate one element even for an empty slice: C requires a non-null pointer. */
    if (count > PTRDIFF_MAX) { rmx_fail("invalid_input", "buffer length exceeds host size"); }
    mxArray *out = mxCreateNumericMatrix((mwSize)(count == 0 ? 1 : count), 1, cls, mxREAL);
    mxSetM(out, (mwSize)count);
    return out;
}
static void rmx_convert(mxArray *out, const mxArray *arg, const double *data, size_t count, mxClassID cls)
{
    for (size_t i = 0; i < count; i++) {
        const double v = data[i];
        if ((cls == mxUINT64_CLASS || cls == mxUINT32_CLASS) &&
            !(v >= 0 && v < (cls == mxUINT32_CLASS ? 4294967296.0 : RMX_TWO_POW_64) && floor(v) == v)) {
            rmx_fail("invalid_input", "integer input is outside its range");
        }
        if (cls == mxUINT64_CLASS) {
            ((uint64_t *)mxGetData(out))[i] = mxIsInt64(arg) ?
                (uint64_t)((const int64_t *)mxGetData(arg))[i] : (uint64_t)v;
        }
        else if (cls == mxUINT32_CLASS) { ((uint32_t *)mxGetData(out))[i] = (uint32_t)v; }
        else if (cls == mxSINGLE_CLASS) { ((float *)mxGetData(out))[i] = (float)v; }
        else { ((double *)mxGetData(out))[i] = v; }
    }
}
static mxArray *rmx_copy(const mxArray *arg, mxClassID cls, int scalar)
{
    const size_t count = mxGetNumberOfElements(arg);
    if ((!mxIsNumeric(arg) && !mxIsLogical(arg)) || mxIsComplex(arg) || mxIsSparse(arg) ||
        mxGetNumberOfDimensions(arg) != 2 ||
        (count != 0 && mxGetM(arg) != 1 && mxGetN(arg) != 1) || (scalar && count != 1)) {
        rmx_fail("invalid_input", "expected a real full vector or scalar");
    }
    if (mxGetClassID(arg) == cls) {
        mxArray *out = rmx_buffer(count, cls);
        if (count != 0) {
            (void)memcpy(mxGetData(out), mxGetData(arg), count * mxGetElementSize(arg));
        }
        return out;
    }
    mxArray *converted = NULL;
    mxArray *input = mxDuplicateArray(arg);
    if (mexCallMATLAB(1, &converted, 1, &input, "double") != 0) {
        rmx_fail("invalid_input", "cannot convert numeric vector");
    }
    mxDestroyArray(input);
    const double *data = mxGetPr(converted);
    mxArray *out = rmx_buffer(count, cls);
    rmx_convert(out, arg, data, count, cls);
    mxDestroyArray(converted);
    return out;
}
typedef struct rmx_slice_entry {
    const char *name;
    int32_t (*call)(const mxArray **a, mxArray **b, rmx_words *src, rm_sampling_error_detail *dt);
    int nargs;
    int nout;
} rmx_slice_entry;
#include "ricemath_sampling_mex_slices.h"
static const rmx_slice_entry *rmx_slice_find(const char *name, size_t capacity, int single)
{
    if (single && strlen(name) + 4 < capacity) {
        char candidate[64];
        (void)snprintf(candidate, sizeof candidate, "%.59s_f32", name);
        for (size_t j = 0; j < sizeof rmx_slices / sizeof rmx_slices[0]; j++) {
            if (strcmp(candidate, rmx_slices[j].name) == 0) { return &rmx_slices[j]; }
        }
    }
    for (size_t j = 0; j < sizeof rmx_slices / sizeof rmx_slices[0]; j++) {
        if (strcmp(name, rmx_slices[j].name) == 0) { return &rmx_slices[j]; }
    }
    rmx_fail("unknown_function", "no such slice function");
    return &rmx_slices[0];
}
static void rmx_slice_run(int nlhs, mxArray **plhs, int nrhs, const mxArray **prhs)
{
    char name[64];
    if (nrhs < 4 || mxGetString(prhs[1], name, sizeof name) != 0 || !mxIsUint64(prhs[3])) {
        rmx_fail("invalid_input", "slice call requires a name, precision and uint64 words");
    }
    const rmx_slice_entry *e = rmx_slice_find(name, sizeof name, mxGetScalar(prhs[2]) != 0.0);
    if (nrhs != e->nargs + 4 || nlhs != e->nout + 1) {
        rmx_fail("invalid_input", "wrong number of slice arguments or outputs");
    }
    mxArray *out[4] = {NULL, NULL, NULL, NULL};
    rmx_words src = {(const uint64_t *)mxGetData(prhs[3]), mxGetNumberOfElements(prhs[3]), 0, 0};
    rm_sampling_error_detail dt;
    (void)memset(&dt, 0, sizeof dt);
    const int32_t status = e->call(&prhs[4], out, &src, &dt);
    if (src.dry != 0) { rmx_fail("words", "the words of the random source are exhausted"); }
    plhs[e->nout] = rmx_detail(status, &dt);
    if (status != 0) {
        for (int k = 0; k < e->nout; k++) {
            mxDestroyArray(out[k]);
            out[k] = mxCreateDoubleMatrix(0, 0, mxREAL);
        }
    }
    for (int k = 0; k < e->nout; k++) {
        if (k < nlhs) { plhs[k] = out[k]; }
        else { mxDestroyArray(out[k]); }
    }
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
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rmx_table[i].name));
        }
    } else if (strcmp(command, "slice") == 0) {
        rmx_slice_run(nlhs, plhs, nrhs, prhs);
    } else if (strcmp(command, "call") == 0) {
        if (nlhs != 2) { rmx_fail("invalid_input", "call requires result and detail outputs"); }
        rmx_run(plhs, nrhs, prhs);
    } else {
        rmx_fail("invalid_input", "unknown command");
    }
}
