/* Uncertainty, finite-difference, AAA, n-dimensional grid and scattered-point commands of the
 * MEX gateway. Included twice by mex_core.c, after mex_splines.h, with the same SP_ macros:
 * once for double and once for float. It defines the function MS_RUN(name, a, res, d), which
 * returns 1 when it knows the command name and 0 otherwise. */

static SP_END MSN(end)(const mxArray *const *a)
{
    const double k = ms_num(a[0]);
    SP_END e;
    e.kind = (k >= 0.0 && k <= 3.0 && k == (double)(int32_t)k) ? (int32_t)k : -1;
    e.left = (SP_T)ms_num(a[1]);
    e.right = (SP_T)ms_num(a[2]);
    return e;
}

static mxArray *MSN(pair)(const SP_T *o, int32_t rule)
{
    mxArray *r = SP_STRUCT2("value", mxCreateDoubleScalar((double)o[0]), "uncertainty",
                            mxCreateDoubleScalar((double)o[1]));
    if (rule >= 0) {
        const char *names[3] = {"value", "uncertainty", "rule_switch"};
        mxArray *q = mxCreateStructMatrix(1, 1, 3, names);
        mxSetField(q, 0, "value", mxCreateDoubleScalar((double)o[0]));
        mxSetField(q, 0, "uncertainty", mxCreateDoubleScalar((double)o[1]));
        mxSetField(q, 0, "rule_switch", mxCreateDoubleScalar((double)rule));
        mxDestroyArray(r);
        return q;
    }
    return r;
}

/* Row-major rows-by-cols data as a MATLAB matrix. */
static mxArray *MSN(matrix)(const SP_T *p, size_t rows, size_t cols)
{
    mxArray *m = mxCreateDoubleMatrix((mwSize)rows, (mwSize)cols, mxREAL);
    double *q = mxGetPr(m);
    for (size_t r = 0; r < rows; r++) {
        for (size_t c = 0; c < cols; c++) { q[c * rows + r] = (double)p[r * cols + c]; }
    }
    return m;
}

/* Value with uncertainty: linear_u, linear_u_cov, linear_u_xq, covariance_between_linear. */
static int32_t MSN(linear_group)(const char *name, const mxArray *const *a, mxArray **res,
                                 rm_interp_error_detail *d)
{
    size_t n[3] = {0, 0, 0};
    int32_t st;
    SP_T o[2] = {0, 0};
    const SP_T *x = SP_VEC(a[0], &n[0]);
    if (strcmp(name, "covariance_between_linear") == 0) {
        const SP_T *u = SP_VEC(a[1], &n[1]);
        st = SP_FN(covariance_between_linear)(x, n[0], u, n[1], (SP_T)ms_num(a[2]),
                                              (SP_T)ms_num(a[3]), o, d);
        *res = mxCreateDoubleScalar((double)o[0]);
        return st;
    }
    const SP_T *y = SP_VEC(a[1], &n[1]);
    const SP_T *u = SP_VEC(a[2], &n[2]);
    if (strcmp(name, "linear_u") == 0) {
        st = SP_FN(linear_u)(x, n[0], y, n[1], u, n[2], (SP_T)ms_num(a[3]), o, d);
    } else if (strcmp(name, "linear_u_cov") == 0) {
        st = SP_FN(linear_u_cov)(x, n[0], y, n[1], u, n[2], (SP_T)ms_num(a[3]), o, d);
    } else {
        st = SP_FN(linear_u_xq)(x, n[0], y, n[1], u, n[2], (SP_T)ms_num(a[3]),
                                (SP_T)ms_num(a[4]), o, d);
    }
    *res = MSN(pair)(o, -1);
    return st;
}

/* Cubic spline with uncertainty: cubic_u, cubic_u_cov, cubic_u_xq, covariance_between_cubic. */
static int32_t MSN(cubic_group)(const char *name, const mxArray *const *a, mxArray **res,
                                rm_interp_error_detail *d)
{
    size_t n[3] = {0, 0, 0};
    int32_t st;
    SP_T o[2] = {0, 0};
    const SP_T *x = SP_VEC(a[0], &n[0]);
    if (strcmp(name, "covariance_between_cubic") == 0) {
        const SP_T *u = SP_VEC(a[1], &n[1]);
        SP_T *w = (SP_T *)mxCalloc(5U * n[0] + 1U, sizeof(SP_T));
        st = SP_FN(covariance_between_cubic)(x, n[0], u, n[1], MSN(end)(a + 2),
                                             (SP_T)ms_num(a[5]), (SP_T)ms_num(a[6]), w,
                                             5U * n[0], o, d);
        *res = mxCreateDoubleScalar((double)o[0]);
        return st;
    }
    const SP_T *y = SP_VEC(a[1], &n[1]);
    const SP_T *u = SP_VEC(a[2], &n[2]);
    SP_T *w = (SP_T *)mxCalloc(4U * n[0] + 1U, sizeof(SP_T));
    const SP_END e = MSN(end)(a + 3);
    const SP_T xq = (SP_T)ms_num(a[6]);
    if (strcmp(name, "cubic_u") == 0) {
        st = SP_FN(cubic_u)(x, n[0], y, n[1], u, n[2], e, xq, w, 4U * n[0], o, d);
    } else if (strcmp(name, "cubic_u_cov") == 0) {
        st = SP_FN(cubic_u_cov)(x, n[0], y, n[1], u, n[2], e, xq, w, 4U * n[0], o, d);
    } else {
        st = SP_FN(cubic_u_xq)(x, n[0], y, n[1], u, n[2], e, xq, (SP_T)ms_num(a[7]), w,
                               4U * n[0], o, d);
    }
    *res = MSN(pair)(o, -1);
    return st;
}

/* PCHIP and Akima with uncertainty: pchip_u, pchip_u_xq, akima_u, akima_u_xq. */
static int32_t MSN(slope_group)(const char *name, const mxArray *const *a, mxArray **res,
                                rm_interp_error_detail *d)
{
    size_t n[3] = {0, 0, 0};
    SP_T o[2] = {0, 0};
    int32_t rule = 0;
    const SP_T *x = SP_VEC(a[0], &n[0]);
    const SP_T *y = SP_VEC(a[1], &n[1]);
    const SP_T *u = SP_VEC(a[2], &n[2]);
    SP_T *w = (SP_T *)mxCalloc(3U * n[0] + 1U, sizeof(SP_T));
    const SP_T xq = (SP_T)ms_num(a[3]);
    const size_t nw = 3U * n[0];
    int32_t st;
    if (strcmp(name, "pchip_u") == 0) {
        st = SP_FN(pchip_u)(x, n[0], y, n[1], u, n[2], xq, w, nw, o, &rule, d);
    } else if (strcmp(name, "akima_u") == 0) {
        st = SP_FN(akima_u)(x, n[0], y, n[1], u, n[2], xq, w, nw, o, &rule, d);
    } else if (strcmp(name, "pchip_u_xq") == 0) {
        st = SP_FN(pchip_u_xq)(x, n[0], y, n[1], u, n[2], xq, (SP_T)ms_num(a[4]), w, nw, o,
                               &rule, d);
    } else {
        st = SP_FN(akima_u_xq)(x, n[0], y, n[1], u, n[2], xq, (SP_T)ms_num(a[4]), w, nw, o,
                               &rule, d);
    }
    *res = MSN(pair)(o, rule);
    return st;
}

/* Weights, noise gain and derivatives of sampled data. */
static int32_t MSN(fd_group)(const char *name, const mxArray *const *a, mxArray **res,
                             rm_interp_error_detail *d)
{
    size_t n[3] = {0, 0, 0};
    int32_t st = 0;
    if (strcmp(name, "fd_weights") == 0 || strcmp(name, "fd_weights_all_orders") == 0) {
        const int all = strcmp(name, "fd_weights_all_orders") == 0;
        const SP_T *nodes = SP_VEC(a[1], &n[0]);
        const size_t order = sp_size(a[2]);
        const size_t rows = all ? order + 1U : 1U;
        const size_t len = ms_len(rows, n[0]);
        SP_T *o = (SP_T *)mxCalloc(len + 1U, sizeof(SP_T));
        SP_T *w = (SP_T *)mxCalloc(n[0] + 1U, sizeof(SP_T));
        const SP_T x0 = (SP_T)ms_num(a[0]);
        st = all ? SP_FN(fd_weights_all_orders)(x0, nodes, n[0], order, o, len, d)
                 : SP_FN(fd_weights)(x0, nodes, n[0], order, o, len, w, n[0], d);
        *res = MSN(matrix)(o, rows, n[0]);
    } else if (strcmp(name, "fd_stencil_uniform") == 0) {
        SP_T o[40] = {0};
        size_t count = 0;
        const double k = ms_num(a[2]);
        const int32_t kind = (k >= 0.0 && k <= 2.0 && k == (double)(int32_t)k) ? (int32_t)k : -1;
        st = SP_FN(fd_stencil_uniform)(sp_size(a[0]), sp_size(a[1]), kind, o, 33U, &count, d);
        *res = SP_OUT(o, count <= 33U ? count : 0U, count <= 33U ? count : 1U);
    } else if (strcmp(name, "noise_gain") == 0) {
        SP_T o = 0;
        const SP_T *wt = SP_VEC(a[0], &n[0]);
        st = SP_FN(noise_gain)(wt, n[0], &o, d);
        *res = mxCreateDoubleScalar((double)o);
    } else if (strcmp(name, "derivative_sampled") == 0 ||
               strcmp(name, "derivative_sampled_u") == 0) {
        const int u = strcmp(name, "derivative_sampled_u") == 0;
        const SP_T *x = SP_VEC(a[0], &n[0]);
        const SP_T *y = SP_VEC(a[1], &n[1]);
        const SP_T *uy = u ? SP_VEC(a[2], &n[2]) : NULL;
        const size_t order = sp_size(a[u ? 3 : 2]);
        const size_t pts = sp_size(a[u ? 4 : 3]);
        SP_T *o = (SP_T *)mxCalloc(n[0] + 1U, sizeof(SP_T));
        SP_T *ou = (SP_T *)mxCalloc(n[0] + 1U, sizeof(SP_T));
        st = u ? SP_FN(derivative_sampled_u)(x, n[0], y, n[1], uy, n[2], order, pts, o, n[0], ou,
                                             n[0], d)
               : SP_FN(derivative_sampled)(x, n[0], y, n[1], order, pts, o, n[0], d);
        *res = u ? SP_STRUCT2("value", SP_OUT(o, n[0], n[0]), "uncertainty",
                              SP_OUT(ou, n[0], n[0]))
                 : SP_OUT(o, n[0], n[0]);
    } else if (strcmp(name, "derivative_at") == 0) {
        SP_T o = 0;
        const SP_T *x = SP_VEC(a[0], &n[0]);
        const SP_T *y = SP_VEC(a[1], &n[1]);
        st = SP_FN(derivative_at)(x, n[0], y, n[1], (SP_T)ms_num(a[2]), sp_size(a[3]),
                                  sp_size(a[4]), &o, d);
        *res = mxCreateDoubleScalar((double)o);
    } else {
        SP_T o[2] = {0, 0};
        const SP_T *x = SP_VEC(a[0], &n[0]);
        const SP_T *y = SP_VEC(a[1], &n[1]);
        const SP_T *uy = SP_VEC(a[2], &n[2]);
        st = SP_FN(derivative_at_u)(x, n[0], y, n[1], uy, n[2], (SP_T)ms_num(a[3]),
                                    sp_size(a[4]), sp_size(a[5]), o, d);
        *res = MSN(pair)(o, -1);
    }
    return st;
}

/* Influence weights of the table values. */
static int32_t MSN(influence_group)(const char *name, const mxArray *const *a, mxArray **res,
                                    rm_interp_error_detail *d)
{
    size_t n = 0;
    const SP_T *x = SP_VEC(a[0], &n);
    SP_T *o = (SP_T *)mxCalloc(n + 1U, sizeof(SP_T));
    int32_t st;
    if (strcmp(name, "influence_weights_linear") == 0) {
        st = SP_FN(influence_weights_linear)(x, n, (SP_T)ms_num(a[1]), o, n, d);
    } else {
        SP_T *w = (SP_T *)mxCalloc(3U * n + 1U, sizeof(SP_T));
        st = SP_FN(influence_weights_cubic)(x, n, MSN(end)(a + 1), (SP_T)ms_num(a[4]), o, n, w,
                                            3U * n, d);
    }
    *res = SP_OUT(o, n, n);
    return st;
}

/* AAA rational approximation. */
static int32_t MSN(aaa_group)(const char *name, const mxArray *const *a, mxArray **res,
                              rm_interp_error_detail *d)
{
    size_t n[2] = {0, 0};
    int32_t st;
    if (strcmp(name, "aaa_eval") == 0) {
        SP_T o = 0;
        const SP_T *fit = SP_VEC(a[0], &n[0]);
        st = SP_FN(aaa_eval)(fit, n[0], (SP_T)ms_num(a[1]), &o, d);
        *res = mxCreateDoubleScalar((double)o);
    } else {
        const SP_T *z = SP_VEC(a[0], &n[0]);
        const SP_T *f = SP_VEC(a[1], &n[1]);
        const size_t md = sp_size(a[3]);
        const size_t cap = md > 61U ? 61U : md;
        const size_t nw = ms_len(rm_interp_aaa_work_len(n[0], cap), 1U);
        SP_T *o = (SP_T *)mxCalloc(3U * cap + 1U, sizeof(SP_T));
        SP_T *w = (SP_T *)mxCalloc(nw + 1U, sizeof(SP_T));
        size_t m = 0;
        st = SP_FN(aaa_fit)(z, f, n[0], (SP_T)ms_num(a[2]), md, o, 3U * cap, w, nw, &m, d);
        *res = SP_OUT(o, m <= cap ? 3U * m : 0U, m <= cap ? 3U * m : 1U);
    }
    return st;
}

/* Grids with three or more axes. axes: all axes in one vector; axis_len: their lengths. */
static int32_t MSN(grid_group)(const char *name, const mxArray *const *a, mxArray **res,
                               rm_interp_error_detail *d)
{
    size_t n[4] = {0, 0, 0, 0};
    int32_t st;
    if (strcmp(name, "linear3") == 0 || strcmp(name, "tricubic") == 0 ||
        strcmp(name, "tricubic_slopes") == 0) {
        const SP_T *x = SP_VEC(a[0], &n[0]);
        const SP_T *y = SP_VEC(a[1], &n[1]);
        const SP_T *w = SP_VEC(a[2], &n[2]);
        const SP_T *z = SP_VEC(a[3], &n[3]);
        if (strcmp(name, "tricubic_slopes") == 0) {
            const size_t ns = ms_len(rm_interp_tricubic_slopes_len(n[0], n[1], n[2]), 1U);
            const size_t longest = n[0] > n[1] ? (n[0] > n[2] ? n[0] : n[2])
                                               : (n[1] > n[2] ? n[1] : n[2]);
            SP_T *s = (SP_T *)mxCalloc(ns + 1U, sizeof(SP_T));
            SP_T *wk = (SP_T *)mxCalloc(3U * longest + 1U, sizeof(SP_T));
            st = SP_FN(tricubic_slopes)(x, n[0], y, n[1], w, n[2], z, n[3], wk, 3U * longest, s,
                                        ns, d);
            *res = SP_OUT(s, ns, ns);
            return st;
        }
        size_t np = 0, ns = 0;
        const SP_T *s = strcmp(name, "tricubic") == 0 ? SP_VEC(a[4], &ns) : NULL;
        const SP_T *p = SP_VEC(a[strcmp(name, "tricubic") == 0 ? 5 : 4], &np);
        const int32_t out = ms_i32(a[strcmp(name, "tricubic") == 0 ? 6 : 5]);
        SP_T o[4] = {0, 0, 0, 0};
        if (np != 3U) { fail("invalid_input", "p must have 3 values"); }
        st = s != NULL ? SP_FN(tricubic)(x, n[0], y, n[1], w, n[2], z, n[3], s, ns, p, out, o, d)
                       : SP_FN(linear3)(x, n[0], y, n[1], w, n[2], z, n[3], p, out, o, d);
        *res = SP_OUT(o, 4U, 4U);
        return st;
    }
    {
        size_t cnt = 0;
        const SP_T *axes = SP_VEC(a[0], &n[0]);
        const SP_T *lens = SP_VEC(a[1], &n[1]);
        const SP_T *z = SP_VEC(a[2], &n[2]);
        const SP_T *p = SP_VEC(a[3], &n[3]);
        size_t al[8] = {0, 0, 0, 0, 0, 0, 0, 0};
        const int32_t out = ms_i32(a[4]);
        SP_T g[8] = {0, 0, 0, 0, 0, 0, 0, 0};
        SP_T o = 0;
        if (n[1] < 1U || n[1] > 8U) { fail("invalid_input", "axis_len must have 1 to 8 values"); }
        for (size_t i = 0; i < n[1]; i++) {
            if (!(lens[i] >= 0 && lens[i] < (SP_T)1e9) || lens[i] != (SP_T)(size_t)lens[i]) {
                fail("invalid_input", "axis_len must hold whole numbers");
            }
            al[i] = (size_t)lens[i];
            cnt += al[i];
        }
        if (cnt != n[0]) { fail("length_mismatch", "axes must hold sum(axis_len) values"); }
        if (strcmp(name, "linear_nd_grad") == 0) {
            st = SP_FN(linear_nd_grad)(axes, al, n[1], z, n[2], p, n[3], out, &o, g, n[1], d);
            *res = SP_STRUCT2("value", mxCreateDoubleScalar((double)o), "grad",
                              SP_OUT(g, n[1], n[1]));
        } else {
            st = strcmp(name, "linear_nd") == 0
                     ? SP_FN(linear_nd)(axes, al, n[1], z, n[2], p, n[3], out, &o, d)
                     : SP_FN(nearest_nd)(axes, al, n[1], z, n[2], p, n[3], out, &o, d);
            *res = mxCreateDoubleScalar((double)o);
        }
    }
    return st;
}

/* Scattered points: rbf_fit, rbf_value, idw_value. */
static int32_t MSN(scatter_group)(const char *name, const mxArray *const *a, mxArray **res,
                                  rm_interp_error_detail *d)
{
    size_t n[4] = {0, 0, 0, 0};
    int32_t st;
    if (strcmp(name, "idw_value") == 0) {
        const size_t dim = sp_size(a[0]);
        const SP_T *pts = SP_VEC(a[1], &n[0]);
        const SP_T *y = SP_VEC(a[2], &n[1]);
        const SP_T *p = SP_VEC(a[4], &n[2]);
        SP_T o = 0;
        if (dim == 0U) { fail("invalid_input", "dim must be 1 to 3"); }
        st = SP_FN(idw_value)(dim, pts, y, n[1], (uint32_t)sp_size(a[3]), p, &o, d);
        *res = mxCreateDoubleScalar((double)o);
        return st;
    }
    const int32_t kernel = ms_i32(a[0]);
    const size_t dim = sp_size(a[1]);
    const SP_T *pts = SP_VEC(a[2], &n[0]);
    if (dim == 0U) { fail("invalid_input", "dim must be 1 to 3"); }
    const size_t np = n[0] / dim;
    const size_t nc = ms_len(rm_interp_rbf_coef_len(kernel, dim, np), 1U);
    SP_T o = 0;
    if (strcmp(name, "rbf_value") == 0) {
        const SP_T *coef = SP_VEC(a[3], &n[1]);
        const SP_T *p = SP_VEC(a[5], &n[2]);
        st = SP_FN(rbf_value)(kernel, dim, pts, np, coef, n[1], (SP_T)ms_num(a[4]), p, &o, d);
        *res = mxCreateDoubleScalar((double)o);
    } else {
        const SP_T *y = SP_VEC(a[3], &n[1]);
        const size_t nw = ms_len(rm_interp_rbf_work_len(kernel, dim, np), 1U);
        SP_T *coef = (SP_T *)mxCalloc(nc + 1U, sizeof(SP_T));
        SP_T *w = (SP_T *)mxCalloc(nw + 1U, sizeof(SP_T));
        st = SP_FN(rbf_fit)(kernel, dim, pts, y, n[1], (SP_T)ms_num(a[4]), (SP_T)ms_num(a[5]),
                            w, nw, coef, nc, &o, d);
        *res = SP_STRUCT2("coef", SP_OUT(coef, nc, nc), "cond", mxCreateDoubleScalar((double)o));
    }
    return st;
}

static int MS_RUN(const char *name, const mxArray *const *a, mxArray **res,
                  rm_interp_error_detail *d, int32_t *st)
{
    static const struct { const char *name; int group; size_t nargs; } list[] = MS_COMMANDS;
    for (size_t i = 0; i < RM_COUNT(list); i++) {
        if (strcmp(name, list[i].name) != 0) { continue; }
        switch (list[i].group) {
        case 0: *st = MSN(linear_group)(name, a, res, d); break;
        case 1: *st = MSN(cubic_group)(name, a, res, d); break;
        case 2: *st = MSN(slope_group)(name, a, res, d); break;
        case 3: *st = MSN(fd_group)(name, a, res, d); break;
        case 4: *st = MSN(influence_group)(name, a, res, d); break;
        case 5: *st = MSN(aaa_group)(name, a, res, d); break;
        case 6: *st = MSN(grid_group)(name, a, res, d); break;
        default: *st = MSN(scatter_group)(name, a, res, d); break;
        }
        return 1;
    }
    return 0;
}
