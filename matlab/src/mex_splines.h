/* B-spline and smoothing-spline commands of the MEX gateway.
 * This file is included twice by mex_core.c: once with SP_T double and once with SP_T float.
 * Each inclusion defines the function SP_RUN(name, a, na, res, d) for one precision. */

static const SP_T *SP_VEC(const mxArray *a, size_t *len)
{
    size_t n = 0;
    const double *src = real_array(a, &n);
    SP_T *p = (SP_T *)mxMalloc((n + 1U) * sizeof(SP_T));
    for (size_t i = 0; i < n; i++) { p[i] = (SP_T)src[i]; }
    *len = n;
    return p;
}

static mxArray *SP_OUT(const SP_T *p, size_t n, size_t rows)
{
    mxArray *m = mxCreateDoubleMatrix((mwSize)rows, (mwSize)(rows != 0U ? n / rows : 0U), mxREAL);
    double *q = mxGetPr(m);
    for (size_t i = 0; i < n; i++) { q[i] = (double)p[i]; }
    return m;
}

static mxArray *SP_STRUCT2(const char *n0, mxArray *v0, const char *n1, mxArray *v1)
{
    const char *names[2] = {n0, n1};
    mxArray *r = mxCreateStructMatrix(1, 1, 2, names);
    mxSetField(r, 0, n0, v0);
    mxSetField(r, 0, n1, v1);
    return r;
}

static int32_t SP_RUN(const char *name, const mxArray *const *a, mxArray **res,
                      rm_interp_error_detail *d)
{
    size_t n[8] = {0, 0, 0, 0, 0, 0, 0, 0};
    int32_t st = 0;
    if (strcmp(name, "bspline_basis") == 0 || strcmp(name, "bspline_basis_derivs") == 0) {
        const int derivs = strcmp(name, "bspline_basis_derivs") == 0;
        const SP_T *t = SP_VEC(a[0], &n[0]);
        const size_t k = sp_size(a[1]), order = derivs ? sp_size(a[3]) : 0U;
        const size_t len = derivs ? (order + 1U) * (k + 1U) : k + 1U;
        SP_T *o = (SP_T *)mxCalloc(len + 1U, sizeof(SP_T));
        size_t span = 0;
        const SP_T x = (SP_T)mxGetScalar(a[2]);
        st = derivs ? SP_FN(bspline_basis_derivs)(t, n[0], k, x, order, o, len, &span, d)
                    : SP_FN(bspline_basis)(t, n[0], k, x, o, len, &span, d);
        *res = SP_STRUCT2("values", SP_OUT(o, len, derivs ? order + 1U : 1U), "span",
                          mxCreateDoubleScalar((double)span));
    } else if (strcmp(name, "bspline_value") == 0 || strcmp(name, "bspline_derivative") == 0 ||
               strcmp(name, "bspline_integral") == 0) {
        const SP_T *t = SP_VEC(a[0], &n[0]);
        const SP_T *c = SP_VEC(a[1], &n[1]);
        const size_t k = sp_size(a[2]);
        const SP_T x = (SP_T)mxGetScalar(a[3]);
        SP_T o = 0;
        if (strcmp(name, "bspline_value") == 0) {
            st = SP_FN(bspline_value)(t, n[0], c, n[1], k, x, &o, d);
        } else if (strcmp(name, "bspline_derivative") == 0) {
            st = SP_FN(bspline_derivative)(t, n[0], c, n[1], k, x, sp_size(a[4]),
                                           (int32_t)mxGetScalar(a[5]), &o, d);
        } else {
            st = SP_FN(bspline_integral)(t, n[0], c, n[1], k, x, (SP_T)mxGetScalar(a[4]), &o, d);
        }
        *res = mxCreateDoubleScalar((double)o);
    } else if (strcmp(name, "bspline_insert_knot") == 0) {
        const SP_T *t = SP_VEC(a[0], &n[0]);
        const SP_T *c = SP_VEC(a[1], &n[1]);
        SP_T *to = (SP_T *)mxCalloc(n[0] + 2U, sizeof(SP_T));
        SP_T *co = (SP_T *)mxCalloc(n[1] + 2U, sizeof(SP_T));
        st = SP_FN(bspline_insert_knot)(t, n[0], c, n[1], sp_size(a[2]), (SP_T)mxGetScalar(a[3]), to,
                                        n[0] + 1U, co, n[1] + 1U, d);
        *res = SP_STRUCT2("t", SP_OUT(to, n[0] + 1U, n[0] + 1U), "c", SP_OUT(co, n[1] + 1U, n[1] + 1U));
    } else if (strcmp(name, "bspline_interpolate_knots") == 0 ||
               strcmp(name, "bspline_least_squares") == 0) {
        const SP_T *t = SP_VEC(a[0], &n[0]);
        const SP_T *x = SP_VEC(a[1], &n[1]);
        const SP_T *y = SP_VEC(a[2], &n[2]);
        const size_t k = sp_size(a[3]);
        const size_t nc = n[0] > k + 1U ? n[0] - k - 1U : 0U;
        const size_t nw = rm_interp_bspline_work_len(nc, k);
        SP_T *c = (SP_T *)mxCalloc(nc + 1U, sizeof(SP_T));
        SP_T *w = (SP_T *)mxCalloc(nw + 1U, sizeof(SP_T));
        st = strcmp(name, "bspline_interpolate_knots") == 0 ? SP_FN(bspline_interpolate_knots)(t, n[0], x, y, n[1], k, c, nc, w, nw, d)
                            : SP_FN(bspline_least_squares)(t, n[0], x, y, n[1], k, c, nc, w, nw, d);
        *res = SP_OUT(c, nc, nc);
    } else if (strcmp(name, "bspline_interpolate") == 0 ||
               strcmp(name, "bspline_interpolate_end") == 0) {
        const int with_end = strcmp(name, "bspline_interpolate_end") == 0;
        const SP_T *x = SP_VEC(a[0], &n[0]);
        const SP_T *y = SP_VEC(a[1], &n[1]);
        const size_t k = sp_size(a[2]);
        const int32_t end = with_end ? (int32_t)mxGetScalar(a[3]) : 0;
        const SP_T *l = with_end ? SP_VEC(a[4], &n[2]) : NULL;
        const SP_T *r = with_end ? SP_VEC(a[5], &n[3]) : NULL;
        const size_t nt = end == 0 ? n[0] + k + 1U : n[0] + 2U * k;
        const size_t nc = end == 0 ? n[0] : (n[0] + k > 1U ? n[0] + k - 1U : 0U);
        const size_t nw = rm_interp_bspline_work_len(nc, k);
        SP_T *t = (SP_T *)mxCalloc(nt + 1U, sizeof(SP_T));
        SP_T *c = (SP_T *)mxCalloc(nc + 1U, sizeof(SP_T));
        SP_T *w = (SP_T *)mxCalloc(nw + 1U, sizeof(SP_T));
        st = with_end ? SP_FN(bspline_interpolate_end)(x, y, n[0], k, end, n[2] != 0U ? l : NULL,
                                                      n[2] != 0U ? r : NULL, n[2], t, nt, c, nc, w, nw, d)
                      : SP_FN(bspline_interpolate)(x, y, n[0], k, t, nt, c, nc, w, nw, d);
        *res = SP_STRUCT2("t", SP_OUT(t, nt, nt), "c", SP_OUT(c, nc, nc));
    } else if (strcmp(name, "floater_hormann_weights") == 0) {
        const SP_T *x = SP_VEC(a[0], &n[0]);
        SP_T *w = (SP_T *)mxCalloc(n[0] + 1U, sizeof(SP_T));
        st = SP_FN(floater_hormann_weights)(x, n[0], sp_size(a[1]), w, d);
        *res = SP_OUT(w, n[0], n[0]);
    } else if (strcmp(name, "barycentric_rational_eval") == 0 ||
               strcmp(name, "barycentric_rational_derivative") == 0) {
        const SP_T *x = SP_VEC(a[0], &n[0]);
        const SP_T *y = SP_VEC(a[1], &n[1]);
        const SP_T *w = SP_VEC(a[2], &n[2]);
        const SP_T t = (SP_T)mxGetScalar(a[3]);
        const int32_t ex = (int32_t)mxGetScalar(a[4]);
        SP_T o = 0;
        if (n[1] != n[0] || n[2] != n[0]) { fail("length_mismatch", "x, y and w must have the same length"); }
        st = strcmp(name, "barycentric_rational_eval") == 0
                 ? SP_FN(barycentric_rational_eval)(x, y, w, n[0], t, ex, &o, d)
                 : SP_FN(barycentric_rational_derivative)(x, y, w, n[0], t, ex, &o, d);
        *res = mxCreateDoubleScalar((double)o);
    } else if (strcmp(name, "floater_hormann") == 0) {
        const SP_T *x = SP_VEC(a[0], &n[0]);
        const SP_T *y = SP_VEC(a[1], &n[1]);
        SP_T *w = (SP_T *)mxCalloc(n[0] + 1U, sizeof(SP_T));
        SP_T o = 0;
        if (n[1] != n[0]) { fail("length_mismatch", "x and y must have the same length"); }
        st = SP_FN(floater_hormann)(x, y, n[0], sp_size(a[2]), w, (SP_T)mxGetScalar(a[3]),
                                    (int32_t)mxGetScalar(a[4]), &o, d);
        *res = mxCreateDoubleScalar((double)o);
    } else {
        const SP_T *x = SP_VEC(a[0], &n[0]);
        const SP_T *y = SP_VEC(a[1], &n[1]);
        const SP_T *wt = SP_VEC(a[2], &n[2]);
        const size_t nw = rm_interp_smoothing_spline_work_len(n[0]);
        SP_T *fit = (SP_T *)mxCalloc(n[0] + 1U, sizeof(SP_T));
        SP_T *slopes = (SP_T *)mxCalloc(n[0] + 1U, sizeof(SP_T));
        SP_T *w = (SP_T *)mxCalloc(nw + 1U, sizeof(SP_T));
        SP_T info[3] = {0, 0, 0};
        const SP_T p = (SP_T)mxGetScalar(a[3]);
        const SP_T *wp = n[2] != 0U ? wt : NULL;
        if (strcmp(name, "smoothing_spline_lambda") == 0) {
            st = SP_FN(smoothing_spline_lambda)(x, y, wp, n[0], p, fit, slopes, w, nw, info, d);
        } else if (strcmp(name, "smoothing_spline_sse") == 0) {
            st = SP_FN(smoothing_spline_sse)(x, y, wp, n[0], p, fit, slopes, w, nw, info, d);
        } else {
            st = SP_FN(smoothing_spline_gcv)(x, y, wp, n[0], 0, fit, slopes, w, nw, info, d);
        }
        const char *names[5] = {"fit", "slopes", "lambda", "edf", "sse"};
        mxArray *r = mxCreateStructMatrix(1, 1, 5, names);
        mxSetField(r, 0, "fit", SP_OUT(fit, n[0], n[0]));
        mxSetField(r, 0, "slopes", SP_OUT(slopes, n[0], n[0]));
        mxSetField(r, 0, "lambda", mxCreateDoubleScalar((double)info[0]));
        mxSetField(r, 0, "edf", mxCreateDoubleScalar((double)info[1]));
        mxSetField(r, 0, "sse", mxCreateDoubleScalar((double)info[2]));
        *res = r;
    }
    return st;
}
