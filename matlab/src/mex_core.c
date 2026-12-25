/* MEX gateway of ricemath.interp: one translation unit over the C library. */
#include <stdio.h>
#include <inttypes.h>
#include <string.h>

#include "mex.h"
#include "ricemath_interp.h"

typedef struct rm_ctx {
    int f32;
    int32_t ext;
    size_t len[4];
    double s[3];
    size_t count;
    const double *a64[4];
    float *a32[4];
} rm_ctx;

typedef int32_t (*rm_adapter)(const rm_ctx *c, rm_interp_error_detail *d, double *out);

typedef struct rm_entry {
    const char *name;
    rm_adapter fn;
    size_t narr;
    size_t nscal;
    size_t nout;
    int has_ext;
    int grid;
    int buffer;
    const char *fields[3];
} rm_entry;

#include "ricemath_interp_mex_table.h"

#define RM_COUNT(a) (sizeof(a) / sizeof((a)[0]))

static void fail(const char *kind, const char *text)
{
    char id[96];
    (void)snprintf(id, sizeof id, "ricemath:interp:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static mxArray *error_result(int32_t st, const rm_interp_error_detail *d)
{
    const char *names[] = {"status", "kind_name", "message", "code", "set", "field", "reason"};
    mxArray *r = mxCreateStructMatrix(1, 1, 7, names);
    char text[256];
    const int32_t kind = rm_interp_error_kind(st);
    switch (kind) {
    case RM_INTERP_NOT_INCREASING:
        (void)snprintf(text, sizeof text, "grid %s is not strictly increasing at index %" PRIu64,
                       d->field, d->index); break;
    case RM_INTERP_NOT_FINITE:
        (void)snprintf(text, sizeof text, "%s[%" PRIu64 "] is not finite", d->field, d->index); break;
    case RM_INTERP_TOO_FEW_POINTS:
    case RM_INTERP_LENGTH_MISMATCH:
    case RM_INTERP_BUFFER_TOO_SHORT:
        (void)snprintf(text, sizeof text, "%s%s has %s%" PRIu64 "%s, %s %" PRIu64,
                       kind == RM_INTERP_TOO_FEW_POINTS ? "grid " : "", d->field,
                       kind == RM_INTERP_TOO_FEW_POINTS ? "" : "length ", d->found,
                       kind == RM_INTERP_TOO_FEW_POINTS ? " points" : "",
                       kind == RM_INTERP_LENGTH_MISMATCH ? "expected" : "needs at least", d->expected);
        break;
    case RM_INTERP_INVALID_INPUT:
        (void)snprintf(text, sizeof text, "invalid input %s: %s", d->field, d->reason); break;
    case RM_INTERP_OUTSIDE_GRID:
        (void)snprintf(text, sizeof text, "the point is outside the grid"); break;
    case RM_INTERP_OUT_OF_RANGE:
        (void)snprintf(text, sizeof text, "%s is out of the range of the float type", d->field); break;
    default:
        (void)snprintf(text, sizeof text, "%s", d->reason); break;
    }
    mxSetField(r, 0, "status", mxCreateDoubleScalar((double)st));
    mxSetField(r, 0, "kind_name", mxCreateString(rm_interp_error_kind_name(st)));
    mxSetField(r, 0, "message", mxCreateString(text));
    mxSetField(r, 0, "code", mxCreateDoubleScalar((double)d->code));
    mxSetField(r, 0, "set", mxCreateDoubleScalar((double)d->set));
    mxSetField(r, 0, "field", mxCreateString(d->field));
    mxSetField(r, 0, "reason", mxCreateString(d->reason));
    const char *numeric[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t counts[] = {d->expected, d->found, d->index};
    for (size_t i = 0; i < 5U; i++) {
        if ((d->set & (1U << i)) == 0U) { continue; }
        mxArray *v;
        if (i < 3U) {
            v = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
            *(uint64_t *)mxGetData(v) = counts[i];
        } else {
            v = mxCreateDoubleScalar(i == 3U ? d->expected_value : d->found_value);
        }
        (void)mxAddField(r, numeric[i]);
        mxSetField(r, 0, numeric[i], v);
    }
    return r;
}

static mxArray *finish_result(mxArray *r, int32_t st,
                              const rm_interp_error_detail *d, mxArray **err)
{
    if (st == 0) { return r; }
    mxDestroyArray(r);
    *err = error_result(st, d);
    return mxCreateDoubleMatrix(0, 0, mxREAL);
}

static const double *real_array(const mxArray *a, size_t *len)
{
    if (!mxIsDouble(a) || mxIsComplex(a) || mxIsSparse(a)) {
        fail("invalid_input", "inputs must be real full numeric arrays");
    }
    *len = mxGetNumberOfElements(a);
    return mxGetPr(a);
}

static float *to_float(const double *src, size_t len)
{
    float *p = (float *)mxMalloc((len + 1U) * sizeof(float));
    for (size_t i = 0; i < len; i++) {
        p[i] = (float)src[i];
    }
    return p;
}

static int same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    return nd == mxGetNumberOfDimensions(b) &&
           memcmp(mxGetDimensions(a), mxGetDimensions(b), (size_t)nd * sizeof(mwSize)) == 0;
}

/* The first argument that is not a scalar gives the shape; the others must match it. */
static const mxArray *shape_owner(const mxArray *const *args, size_t n)
{
    const mxArray *owner = NULL;
    for (size_t i = 0; i < n; i++) {
        if (mxGetNumberOfElements(args[i]) == 1U) {
            continue;
        }
        if (owner == NULL) {
            owner = args[i];
        } else if (!same_dims(owner, args[i])) {
            fail("invalid_input", "inputs must have the same size or be scalar");
        }
    }
    return owner;
}

static int32_t length_mismatch(const rm_entry *e, const rm_ctx *c, size_t i,
                                size_t expected, rm_interp_error_detail *d)
{
    for (size_t axis = 0; axis < (e->grid != 0 ? 2U : 1U); axis++) {
        const size_t minimum = strcmp(e->name, "periodic_spline_slopes") == 0 ? 3U : 2U;
        const int32_t st = c->f32 != 0 ?
            rm_interp_check_grid_f32(c->a32[axis], c->len[axis], minimum, d) :
            rm_interp_check_grid(c->a64[axis], c->len[axis], minimum, d);
        if (st != 0) {
            if (axis == 1U) { (void)snprintf(d->field, sizeof d->field, "y"); }
            return st;
        }
    }
    const char *fields[] = {"x", "y", "d", "slopes"};
    d->code = RM_INTERP_LENGTH_MISMATCH + 256 *
        ((e->grid != 0 || e->buffer == 3 || (e->buffer == 0 && e->nscal != 0U)) ? 1 : (int32_t)(i + 1U));
    d->set = RM_INTERP_DETAIL_EXPECTED | RM_INTERP_DETAIL_FOUND;
    d->expected = (uint64_t)expected;
    d->found = (uint64_t)c->len[i];
    (void)snprintf(d->field, sizeof d->field, "%s", e->grid != 0 && i == 2U ? "z" : fields[i]);
    return d->code;
}

static int32_t length_error(const rm_entry *e, const rm_ctx *c, rm_interp_error_detail *d)
{
    for (size_t i = 1; i < e->narr; i++) {
        if (e->buffer == 3 && i + 1U == e->narr) { continue; }
        if (e->grid != 0 && i == 1U) { continue; }
        const size_t factor = e->grid != 0 ? c->len[1] : 1U;
        const size_t blocks = i == 3U ? 3U : 1U;
        if (factor > ((size_t)-1) / blocks ||
            (factor != 0U && c->len[0] > ((size_t)-1) / blocks / factor)) {
            fail("invalid_input", "grid too large"); return 0;
        }
        const size_t expected = c->len[0] * factor * blocks;
        if (c->len[i] == expected) { continue; }
        return length_mismatch(e, c, i, expected, d);
    }
    return 0;
}

static mxArray *make_result(const rm_entry *e, const mxArray *owner, double *data[3])
{
    const mwSize one[2] = {1, 1};
    const mwSize nd = owner != NULL ? mxGetNumberOfDimensions(owner) : 2;
    const mwSize *dims = owner != NULL ? mxGetDimensions(owner) : one;
    mxArray *arrays[3] = {NULL, NULL, NULL};
    for (size_t m = 0; m < 3U && m < e->nout; m++) {
        arrays[m] = mxCreateNumericArray(nd, dims, mxDOUBLE_CLASS, mxREAL);
        data[m] = mxGetPr(arrays[m]);
    }
    if (e->nout == 1U) {
        return arrays[0];
    }
    const char *names[3] = {e->fields[0], e->fields[1], e->fields[2]};
    mxArray *res = mxCreateStructMatrix(1, 1, (int)e->nout, names);
    for (size_t m = 0; m < 3U && m < e->nout; m++) {
        mxSetField(res, 0, names[m], arrays[m]);
    }
    return res;
}

static void prepare_arrays(const rm_entry *e, rm_ctx *c, const mxArray *const *prhs)
{
    c->f32 = mxGetScalar(prhs[1]) != 0.0;
    for (size_t i = 0; i < RM_COUNT(c->len) && i < e->narr; i++) {
        const mxArray *a = prhs[2U + i];
        if (!(e->grid != 0 && i == 2U) &&
            (mxGetNumberOfDimensions(a) != 2U ||
             (mxGetNumberOfElements(a) != 0U && mxGetM(a) != 1U && mxGetN(a) != 1U))) {
            fail("invalid_input", "slice inputs must be vectors");
        }
        c->a64[i] = real_array(a, &c->len[i]);
        /* Empty C slices need a non-null pointer; query arrays keep their data. */
        static const double empty = 0.0;
        if (c->len[i] == 0U) { c->a64[i] = &empty; }
    }
    for (size_t i = 0; i < RM_COUNT(c->a32) && i < e->narr && c->f32 != 0; i++) {
        c->a32[i] = to_float(c->a64[i], c->len[i]);
    }
}

static void free_arrays(const rm_entry *e, rm_ctx *c)
{
    for (size_t i = 0; i < e->narr && c->f32 != 0; i++) { mxFree(c->a32[i]); }
}

static mxArray *call_buffer(const rm_entry *e, rm_ctx *c,
                            const double *const *sp, const size_t *slen, mxArray **err)
{
    for (size_t j = 0; j < 3U && j < e->nscal; j++) {
        if (sp[j] == NULL) { fail("invalid_input", "missing scalar input"); return NULL; }
        if (slen[j] != 1U) { fail("invalid_input", "end values must be scalar"); }
        c->s[j] = sp[j][0];
    }
    c->count = e->buffer == 3 ? c->len[e->narr - 1U] : c->len[0];
    if (e->buffer == 2) {
        if (c->len[2] > ((size_t)-1) / 3U) { fail("invalid_input", "grid too large"); }
        c->count = 3U * c->len[2];
    }
    if (c->count > ((size_t)-1) / (3U * sizeof(double)) - 1U) {
        fail("invalid_input", "buffer too large");
    }
    mxArray *res = mxCreateDoubleMatrix((mwSize)c->count, 1, mxREAL);
    double *out = mxGetPr(res);
    double empty = 0.0;
    rm_interp_error_detail d;
    (void)memset(&d, 0, sizeof d);
    const int32_t st = e->fn(c, &d, c->count == 0U ? &empty : out);
    return finish_result(res, st, &d, err);
}

static void copy_point(const rm_entry *e, double *const *data, size_t k, const double *o)
{
    for (size_t m = 0; m < 3U && m < e->nout; m++) {
        if (data[m] != NULL) { data[m][k] = o[m]; }
    }
}

static mxArray *call_entry(const rm_entry *e, const mxArray *const *prhs, mxArray **err)
{
    rm_ctx c;
    (void)memset(&c, 0, sizeof c);
    prepare_arrays(e, &c, prhs);
    rm_interp_error_detail lengths;
    (void)memset(&lengths, 0, sizeof lengths);
    const int32_t length_status = length_error(e, &c, &lengths);
    if (length_status != 0) {
        free_arrays(e, &c);
        return finish_result(mxCreateDoubleMatrix(0, 0, mxREAL), length_status, &lengths, err);
    }
    const mxArray *const *sc = prhs + 2U + e->narr;
    static const double zero = 0.0;
    const double *sp[3] = {&zero, &zero, &zero};
    size_t slen[3] = {1, 1, 1};
    for (size_t j = 0; j < 3U && j < e->nscal; j++) {
        sp[j] = real_array(sc[j], &slen[j]);
    }
    if (e->has_ext != 0) {
        const double ext = mxGetScalar(sc[e->nscal]);
        if (ext != 0.0 && ext != 1.0) {
            fail("invalid_input", "extrapolate must be 0 or 1");
        }
        c.ext = (int32_t)ext;
    }
    if (e->buffer != 0) {
        mxArray *result = call_buffer(e, &c, sp, slen, err);
        free_arrays(e, &c);
        return result;
    }
    const mxArray *owner = shape_owner(sc, e->nscal);
    const size_t count = owner != NULL ? mxGetNumberOfElements(owner) : 1U;
    double *data[3] = {NULL, NULL, NULL};
    mxArray *result = make_result(e, owner, data);
    for (size_t k = 0; k < count; k++) {
        rm_interp_error_detail d;
        double o[3] = {0.0, 0.0, 0.0};
        (void)memset(&d, 0, sizeof d);
        for (size_t j = 0; j < 3U && j < e->nscal; j++) {
            c.s[j] = sp[j][slen[j] == 1U ? 0U : k];
        }
        const int32_t st = e->fn(&c, &d, o);
        if (st != 0) {
            free_arrays(e, &c);
            return finish_result(result, st, &d, err);
        }
        copy_point(e, data, k, o);
    }
    free_arrays(e, &c);
    return result;
}

/* A count or index argument: a nonnegative whole number below 1e9, else invalid_input. */
static size_t sp_size(const mxArray *a)
{
    const double v = mxGetScalar(a);
    if (mxGetNumberOfElements(a) != 1U || !(v >= 0.0 && v < 1e9) || v != (double)(size_t)v) {
        fail("invalid_input", "degree, order and count arguments must be whole numbers");
    }
    return (size_t)v;
}


/* A scalar argument: exactly one element. */
static double ms_num(const mxArray *a)
{
    if (mxGetNumberOfElements(a) != 1U) { fail("invalid_input", "scalar argument expected"); }
    return mxGetScalar(a);
}

/* A whole number that fits int32_t (codes: kernel, outside, kind). */
static int32_t ms_i32(const mxArray *a)
{
    const double v = ms_num(a);
    if (!(v >= -1e9 && v <= 1e9) || v != (double)(int32_t)v) {
        fail("invalid_input", "code arguments must be whole numbers");
    }
    return (int32_t)v;
}

/* A buffer length a * b; invalid_input when it is too large (the C library gives SIZE_MAX). */
static size_t ms_len(size_t a, size_t b)
{
    if (a == (size_t)-1 || (b != 0U && a > 100000000U / b)) {
        fail("invalid_input", "invalid size or code argument, or the buffer is too large");
    }
    return a * b;
}

#define MS_COMMANDS \
    {{"linear_u", 0, 4}, {"linear_u_cov", 0, 4}, {"linear_u_xq", 0, 5}, \
     {"covariance_between_linear", 0, 4}, {"cubic_u", 1, 7}, {"cubic_u_cov", 1, 7}, \
     {"cubic_u_xq", 1, 8}, {"covariance_between_cubic", 1, 7}, {"pchip_u", 2, 4}, \
     {"akima_u", 2, 4}, {"pchip_u_xq", 2, 5}, {"akima_u_xq", 2, 5}, \
     {"fd_weights", 3, 3}, {"fd_weights_all_orders", 3, 3}, {"fd_stencil_uniform", 3, 3}, \
     {"noise_gain", 3, 1}, {"derivative_sampled", 3, 4}, {"derivative_sampled_u", 3, 5}, \
     {"derivative_at", 3, 5}, {"derivative_at_u", 3, 6}, {"influence_weights_linear", 4, 2}, \
     {"influence_weights_cubic", 4, 5}, {"aaa_fit", 5, 4}, {"aaa_eval", 5, 2}, \
     {"linear3", 6, 6}, {"tricubic", 6, 7}, {"tricubic_slopes", 6, 4}, \
     {"linear_nd", 6, 5}, {"linear_nd_grad", 6, 5}, {"nearest_nd", 6, 5}, \
     {"idw_value", 7, 5}, {"rbf_fit", 7, 6}, {"rbf_value", 7, 6}}

#define SP_T double
#define SP_NUM(a) ms_num(a)
#define SP_D(x) (x)
#define SP_VEC sp_vec64
#define SP_OUT sp_out64
#define SP_STRUCT2 sp_struct2_64
#define SP_RUN sp_run64
#define SP_END rm_interp_end
#define MS_RUN ms_run64
#define MSN(n) ms64_##n
#define SP_FN(n) rm_interp_##n
#include "mex_splines.h"
#include "mex_misc.h"
#undef SP_T
#undef SP_NUM
#undef SP_D
#undef SP_VEC
#undef SP_OUT
#undef SP_STRUCT2
#undef SP_RUN
#undef SP_END
#undef MS_RUN
#undef MSN
#undef SP_FN

#define SP_T float
#define SP_NUM(a) ((float)ms_num(a))
#define SP_D(x) ((double)(x))
#define SP_VEC sp_vec32
#define SP_OUT sp_out32
#define SP_STRUCT2 sp_struct2_32
#define SP_RUN sp_run32
#define SP_END rm_interp_end_f32
#define MS_RUN ms_run32
#define MSN(n) ms32_##n
#define SP_FN(n) rm_interp_##n##_f32
#include "mex_splines.h"
#include "mex_misc.h"
#undef SP_T
#undef SP_NUM
#undef SP_D
#undef SP_VEC
#undef SP_OUT
#undef SP_STRUCT2
#undef SP_RUN
#undef SP_END
#undef MS_RUN
#undef MSN
#undef SP_FN

/* Command names of the spline functions, with their argument counts. */
static const struct { const char *name; size_t nargs; } sp_list[] = {
    {"bspline_basis", 3}, {"bspline_basis_derivs", 4}, {"bspline_value", 4},
    {"bspline_derivative", 6}, {"bspline_integral", 5}, {"bspline_insert_knot", 4},
    {"bspline_interpolate_knots", 4}, {"bspline_interpolate", 3},
    {"bspline_interpolate_end", 6}, {"bspline_least_squares", 4},
    {"smoothing_spline_lambda", 4}, {"smoothing_spline_sse", 4}, {"smoothing_spline_gcv", 4},
    {"floater_hormann_weights", 2}, {"barycentric_rational_eval", 5},
    {"barycentric_rational_derivative", 5}, {"floater_hormann", 5}};

static int is_spline(const char *name, size_t *nargs)
{
    for (size_t i = 0; i < RM_COUNT(sp_list); i++) {
        if (strcmp(name, sp_list[i].name) == 0) { *nargs = sp_list[i].nargs; return 1; }
    }
    return 0;
}

static mxArray *call_spline(const char *name, const mxArray *const *prhs, mxArray **err)
{
    mxArray *res = NULL;
    rm_interp_error_detail d;
    (void)memset(&d, 0, sizeof d);
    const int32_t st = mxGetScalar(prhs[1]) != 0.0 ? sp_run32(name, prhs + 2, &res, &d)
                                                  : sp_run64(name, prhs + 2, &res, &d);
    if (st != 0 && res != NULL) { return finish_result(res, st, &d, err); }
    return res;
}

static const struct { const char *name; int group; size_t nargs; } ms_list[] = MS_COMMANDS;

static int is_misc(const char *name, size_t *nargs)
{
    for (size_t i = 0; i < RM_COUNT(ms_list); i++) {
        if (ms_list[i].group >= 0 && strcmp(name, ms_list[i].name) == 0) { *nargs = ms_list[i].nargs; return 1; }
    }
    return 0;
}

static mxArray *call_misc(const char *name, const mxArray *const *prhs, mxArray **err)
{
    mxArray *res = NULL;
    rm_interp_error_detail d;
    int32_t st = 0;
    (void)memset(&d, 0, sizeof d);
    const int known = mxGetScalar(prhs[1]) != 0.0 ? ms_run32(name, prhs + 2, &res, &d, &st)
                                                  : ms_run64(name, prhs + 2, &res, &d, &st);
    if (known == 0) { fail("invalid_input", "unknown command"); }
    if (st != 0 && res != NULL) { return finish_result(res, st, &d, err); }
    return res;
}

static void deliver_error(int nlhs, mxArray *plhs[], mxArray *err)
{
    if (nlhs == 2) {
        if (plhs[1] != err) { mxDestroyArray(plhs[1]); }
        plhs[1] = err;
    } else if (mxIsStruct(err)) {
        fail(mxArrayToString(mxGetField(err, 0, "kind_name")),
             mxArrayToString(mxGetField(err, 0, "message")));
    } else {
        mxDestroyArray(err);
    }
}

static mxArray *list_functions(void)
{
    mxArray *out = mxCreateCellMatrix(1, (mwSize)(RM_COUNT(rm_table) + RM_COUNT(sp_list) + RM_COUNT(ms_list)));
    for (size_t i = 0; i < RM_COUNT(rm_table); i++) {
        mxSetCell(out, (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    for (size_t i = 0; i < RM_COUNT(sp_list); i++) {
        mxSetCell(out, (mwIndex)(RM_COUNT(rm_table) + i), mxCreateString(sp_list[i].name));
    }
    for (size_t i = 0; i < RM_COUNT(ms_list); i++) {
        mxSetCell(out, (mwIndex)(RM_COUNT(rm_table) + RM_COUNT(sp_list) + i),
                  mxCreateString(ms_list[i].name));
    }
    return out;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    mxArray *err = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (nlhs > 2) { fail("invalid_input", "at most two outputs are supported"); }
    if (nlhs == 2) { plhs[1] = err; }
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        fail("invalid_input", "the first argument must be a command name");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_interp_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = list_functions();
        return;
    }
    size_t spline_args = 0;
    if (is_spline(name, &spline_args)) {
        if ((size_t)nrhs != 2U + spline_args) {
            fail("invalid_input", "wrong number of arguments");
        }
        plhs[0] = call_spline(name, prhs, &err);
        deliver_error(nlhs, plhs, err);
        return;
    }
    if (is_misc(name, &spline_args)) {
        if ((size_t)nrhs != 2U + spline_args) {
            fail("invalid_input", "wrong number of arguments");
        }
        plhs[0] = call_misc(name, prhs, &err);
        deliver_error(nlhs, plhs, err);
        return;
    }
    for (size_t i = 0; i < RM_COUNT(rm_table); i++) {
        const rm_entry *e = &rm_table[i];
        if (strcmp(name, e->name) != 0) {
            continue;
        }
        if ((size_t)nrhs != 2U + e->narr + e->nscal + (size_t)e->has_ext) {
            fail("invalid_input", "wrong number of arguments");
        }
        plhs[0] = call_entry(e, prhs, &err);
        deliver_error(nlhs, plhs, err);
        return;
    }
    fail("invalid_input", "unknown command");
}
