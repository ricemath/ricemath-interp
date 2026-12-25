/* Worksheet functions with array arguments: every argument is a range or a number (type Q); a number is a range of one cell.
 * Included by xll.c after the helpers numbers, count_value, result and vector_result. */
#define MORE_MAX_ARGS 9
#define MORE_NEED(call) do { int32_t more_status = (call); if (more_status != 0) { return more_status; } } while (0)
struct More { double *a[MORE_MAX_ARGS]; size_t n[MORE_MAX_ARGS]; double *out; double *work; size_t nout; size_t shown; size_t nwork; };
typedef int32_t (*MoreOp)(struct More *m);
static int32_t more_scalar(const struct More *m, size_t i, double *v) {
    if (m->n[i] != 1) { return RM_INTERP_LENGTH_MISMATCH; }
    *v = m->a[i][0]; return RM_INTERP_OK;
}
static int32_t more_count(const struct More *m, size_t i, size_t *v) {
    double d = 0; MORE_NEED(more_scalar(m, i, &d));
    return count_value(d, v) ? RM_INTERP_OK : RM_INTERP_INVALID_INPUT;
}
static int32_t more_flag(const struct More *m, size_t i, int32_t *v) {
    size_t c = 0; MORE_NEED(more_count(m, i, &c));
    if (c > 2) { return RM_INTERP_INVALID_INPUT; }
    *v = (int32_t)c; return RM_INTERP_OK;
}
static int32_t more_end(const struct More *m, size_t i, rm_interp_end *e) {
    if (m->n[i] != 3) { return RM_INTERP_LENGTH_MISMATCH; }
    size_t kind = 0; if (!count_value(m->a[i][0], &kind) || kind > 3) { return RM_INTERP_INVALID_INPUT; }
    e->kind = (int32_t)kind; e->left = m->a[i][1]; e->right = m->a[i][2]; return RM_INTERP_OK;
}
static int32_t more_alloc(struct More *m, size_t nout, size_t nwork) {
    if (nout == 0 || nout > 16384 || nwork > 50331648) { return RM_INTERP_INVALID_INPUT; }
    m->out = calloc(nout, sizeof(*m->out)); m->work = calloc(nwork + 1, sizeof(*m->work));
    m->nout = nout; m->shown = nout; m->nwork = nwork;
    return m->out == NULL || m->work == NULL ? RM_INTERP_UNKNOWN_ERROR : RM_INTERP_OK;
}
static int32_t more_degree(const struct More *m, size_t i, size_t *k) {
    MORE_NEED(more_count(m, i, k)); return *k <= 64 ? RM_INTERP_OK : RM_INTERP_INVALID_INPUT;
}
/* B-splines: t knots, c coefficients, k degree. */
static int32_t op_bspline_basis(struct More *m) {
    size_t k = 0; double x = 0; size_t span = 0; MORE_NEED(more_degree(m, 1, &k)); MORE_NEED(more_scalar(m, 2, &x));
    MORE_NEED(more_alloc(m, k + 1, 0));
    return rm_interp_bspline_basis(m->a[0], m->n[0], k, x, m->out, m->nout, &span, NULL);
}
static int32_t op_bspline_basis_derivs(struct More *m) {
    size_t k = 0; size_t order = 0; double x = 0; size_t span = 0;
    MORE_NEED(more_degree(m, 1, &k)); MORE_NEED(more_scalar(m, 2, &x)); MORE_NEED(more_degree(m, 3, &order));
    MORE_NEED(more_alloc(m, (order + 1) * (k + 1), 0));
    return rm_interp_bspline_basis_derivs(m->a[0], m->n[0], k, x, order, m->out, m->nout, &span, NULL);
}
static int32_t op_bspline_value(struct More *m) {
    size_t k = 0; double x = 0; MORE_NEED(more_degree(m, 2, &k)); MORE_NEED(more_scalar(m, 3, &x)); MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_bspline_value(m->a[0], m->n[0], m->a[1], m->n[1], k, x, m->out, NULL);
}
static int32_t op_bspline_derivative(struct More *m) {
    size_t k = 0; size_t order = 0; double x = 0; int32_t ext = 0;
    MORE_NEED(more_degree(m, 2, &k)); MORE_NEED(more_scalar(m, 3, &x)); MORE_NEED(more_degree(m, 4, &order));
    MORE_NEED(more_flag(m, 5, &ext)); MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_bspline_derivative(m->a[0], m->n[0], m->a[1], m->n[1], k, x, order, ext, m->out, NULL);
}
static int32_t op_bspline_integral(struct More *m) {
    size_t k = 0; double lo = 0; double hi = 0;
    MORE_NEED(more_degree(m, 2, &k)); MORE_NEED(more_scalar(m, 3, &lo)); MORE_NEED(more_scalar(m, 4, &hi)); MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_bspline_integral(m->a[0], m->n[0], m->a[1], m->n[1], k, lo, hi, m->out, NULL);
}
/* The result is the new knots followed by the new coefficients. */
static int32_t op_bspline_insert_knot(struct More *m) {
    size_t k = 0; double x = 0; MORE_NEED(more_degree(m, 2, &k)); MORE_NEED(more_scalar(m, 3, &x));
    MORE_NEED(more_alloc(m, m->n[0] + m->n[1] + 2, 0));
    return rm_interp_bspline_insert_knot(m->a[0], m->n[0], m->a[1], m->n[1], k, x, m->out, m->n[0] + 1, m->out + m->n[0] + 1, m->n[1] + 1, NULL);
}
static int32_t op_bspline_interpolate_knots(struct More *m) {
    size_t k = 0; MORE_NEED(more_degree(m, 3, &k));
    if (m->n[0] < k + 2) { return RM_INTERP_TOO_FEW_POINTS; }
    size_t nc = m->n[0] - k - 1; MORE_NEED(more_alloc(m, nc, rm_interp_bspline_work_len(nc, k)));
    return rm_interp_bspline_interpolate_knots(m->a[0], m->n[0], m->a[1], m->a[2], m->n[1], k, m->out, nc, m->work, m->nwork, NULL);
}
static int32_t op_bspline_least_squares(struct More *m) {
    size_t k = 0; MORE_NEED(more_degree(m, 3, &k));
    if (m->n[0] < k + 2) { return RM_INTERP_TOO_FEW_POINTS; }
    size_t nc = m->n[0] - k - 1; MORE_NEED(more_alloc(m, nc, rm_interp_bspline_work_len(nc, k)));
    return rm_interp_bspline_least_squares(m->a[0], m->n[0], m->a[1], m->a[2], m->n[1], k, m->out, nc, m->work, m->nwork, NULL);
}
/* The result is the knots followed by the coefficients. */
static int32_t op_bspline_interpolate(struct More *m) {
    size_t k = 0; MORE_NEED(more_degree(m, 2, &k)); size_t n = m->n[0]; size_t nt = n + k + 1;
    MORE_NEED(more_alloc(m, nt + n, rm_interp_bspline_work_len(n, k)));
    return rm_interp_bspline_interpolate(m->a[0], m->a[1], n, k, m->out, nt, m->out + nt, n, m->work, m->nwork, NULL);
}
/* The sizes of the end-condition interpolant: the knot count, the coefficient count and the end-derivative count. */
static int32_t end_sizes(const struct More *m, size_t k, size_t end, size_t *nt, size_t *nc, size_t *nend) {
    if (end > 2) { return RM_INTERP_INVALID_INPUT; }
    if (m->n[1] != m->n[0]) { return RM_INTERP_LENGTH_MISMATCH; }
    *nend = end == 2 ? m->n[4] : 0;
    if (end == 2 && m->n[5] != *nend) { return RM_INTERP_LENGTH_MISMATCH; }
    if (end != 0 && k == 0) { return RM_INTERP_INVALID_INPUT; }
    *nt = end == 0 ? m->n[0] + k + 1 : m->n[0] + 2 * k; *nc = end == 0 ? m->n[0] : m->n[0] + k - 1;
    return 0;
}
/* Arguments: x, y, k, end (0 not-a-knot, 1 natural, 2 clamped), left and right end derivatives (one cell each is ignored unless end is 2). */
static int32_t op_bspline_interpolate_end(struct More *m) {
    size_t k = 0; size_t end = 0; size_t nt = 0; size_t nc = 0; size_t nend = 0;
    MORE_NEED(more_degree(m, 2, &k)); MORE_NEED(more_count(m, 3, &end)); MORE_NEED(end_sizes(m, k, end, &nt, &nc, &nend));
    MORE_NEED(more_alloc(m, nt + nc, rm_interp_bspline_work_len(nc, k)));
    return rm_interp_bspline_interpolate_end(m->a[0], m->a[1], m->n[0], k, (int32_t)end, end == 2 ? m->a[4] : NULL, end == 2 ? m->a[5] : NULL, nend,
                                             m->out, nt, m->out + nt, nc, m->work, m->nwork, NULL);
}
/* Smoothing splines: x, y, w (one cell means unit weights), parameter. The result is fit, slopes, then lambda, edf and sse. */
static int32_t smoothing(struct More *m, int kind) {
    double p = 0; MORE_NEED(more_scalar(m, 3, &p)); size_t n = m->n[0];
    const double *w = m->n[2] == 1 && n != 1 ? NULL : m->a[2];
    if (m->n[1] != n || (w != NULL && m->n[2] != n)) { return RM_INTERP_LENGTH_MISMATCH; }
    MORE_NEED(more_alloc(m, 2 * n + 3, rm_interp_smoothing_spline_work_len(n)));
    double *fit = m->out; double *slopes = m->out + n; double *info = m->out + 2 * n;
    if (kind == 0) { return rm_interp_smoothing_spline_lambda(m->a[0], m->a[1], w, n, p, fit, slopes, m->work, m->nwork, info, NULL); }
    if (kind == 1) { return rm_interp_smoothing_spline_sse(m->a[0], m->a[1], w, n, p, fit, slopes, m->work, m->nwork, info, NULL); }
    return rm_interp_smoothing_spline_gcv(m->a[0], m->a[1], w, n, p, fit, slopes, m->work, m->nwork, info, NULL);
}
static int32_t op_smoothing_spline_lambda(struct More *m) { return smoothing(m, 0); }
static int32_t op_smoothing_spline_sse(struct More *m) { return smoothing(m, 1); }
static int32_t op_smoothing_spline_gcv(struct More *m) { return smoothing(m, 2); }
/* AAA: fit returns the support points, their values and the weights. */
static int32_t op_aaa_fit(struct More *m) {
    double tol = 0; size_t deg = 0; size_t used = 0; MORE_NEED(more_scalar(m, 2, &tol)); MORE_NEED(more_count(m, 3, &deg));
    if (deg < 1 || deg > 60 || m->n[1] != m->n[0]) { return deg < 1 || deg > 60 ? RM_INTERP_INVALID_INPUT : RM_INTERP_LENGTH_MISMATCH; }
    MORE_NEED(more_alloc(m, 3 * deg, rm_interp_aaa_work_len(m->n[0], deg)));
    int32_t status = rm_interp_aaa_fit(m->a[0], m->a[1], m->n[0], tol, deg, m->out, m->nout, m->work, m->nwork, &used, NULL);
    if (status == 0) { m->shown = 3 * used; }
    return status;
}
static int32_t op_aaa_eval(struct More *m) {
    double x = 0; MORE_NEED(more_scalar(m, 1, &x)); MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_aaa_eval(m->a[0], m->n[0], x, m->out, NULL);
}
/* Finite differences. */
static int32_t op_fd_weights(struct More *m) {
    double x0 = 0; size_t order = 0; MORE_NEED(more_scalar(m, 0, &x0)); MORE_NEED(more_count(m, 2, &order));
    MORE_NEED(more_alloc(m, m->n[1], m->n[1]));
    return rm_interp_fd_weights(x0, m->a[1], m->n[1], order, m->out, m->nout, m->work, m->nwork, NULL);
}
static int32_t op_fd_weights_all_orders(struct More *m) {
    double x0 = 0; size_t order = 0; MORE_NEED(more_scalar(m, 0, &x0)); MORE_NEED(more_degree(m, 2, &order));
    MORE_NEED(more_alloc(m, (order + 1) * m->n[1], 0));
    return rm_interp_fd_weights_all_orders(x0, m->a[1], m->n[1], order, m->out, m->nout, NULL);
}
/* Arguments: derivative order, accuracy order, kind (0 central, 1 forward, 2 backward). */
static int32_t op_fd_stencil_uniform(struct More *m) {
    size_t order = 0; size_t acc = 0; size_t kind = 0; size_t used = 0;
    MORE_NEED(more_count(m, 0, &order)); MORE_NEED(more_count(m, 1, &acc)); MORE_NEED(more_count(m, 2, &kind));
    if (kind > 2) { return RM_INTERP_INVALID_INPUT; }
    MORE_NEED(more_alloc(m, 64, 0));
    int32_t status = rm_interp_fd_stencil_uniform(order, acc, (int32_t)kind, m->out, m->nout, &used, NULL);
    if (status == 0) { m->shown = used; }
    return status;
}
static int32_t op_derivative_sampled(struct More *m) {
    size_t order = 0; size_t points = 0; MORE_NEED(more_count(m, 2, &order)); MORE_NEED(more_count(m, 3, &points));
    MORE_NEED(more_alloc(m, m->n[0], 0));
    return rm_interp_derivative_sampled(m->a[0], m->n[0], m->a[1], m->n[1], order, points, m->out, m->nout, NULL);
}
static int32_t op_derivative_at(struct More *m) {
    double xq = 0; size_t order = 0; size_t points = 0;
    MORE_NEED(more_scalar(m, 2, &xq)); MORE_NEED(more_count(m, 3, &order)); MORE_NEED(more_count(m, 4, &points)); MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_derivative_at(m->a[0], m->n[0], m->a[1], m->n[1], xq, order, points, m->out, NULL);
}
/* The result is the derivatives followed by their standard deviations. */
static int32_t op_derivative_sampled_u(struct More *m) {
    size_t order = 0; size_t points = 0; MORE_NEED(more_count(m, 3, &order)); MORE_NEED(more_count(m, 4, &points));
    MORE_NEED(more_alloc(m, 2 * m->n[0], 0));
    return rm_interp_derivative_sampled_u(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], order, points, m->out, m->n[0], m->out + m->n[0], m->n[0], NULL);
}
static int32_t op_derivative_at_u(struct More *m) {
    double xq = 0; size_t order = 0; size_t points = 0;
    MORE_NEED(more_scalar(m, 3, &xq)); MORE_NEED(more_count(m, 4, &order)); MORE_NEED(more_count(m, 5, &points)); MORE_NEED(more_alloc(m, 2, 0));
    return rm_interp_derivative_at_u(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], xq, order, points, m->out, NULL);
}
static int32_t op_noise_gain(struct More *m) {
    MORE_NEED(more_alloc(m, 1, 0)); return rm_interp_noise_gain(m->a[0], m->n[0], m->out, NULL);
}
static int32_t op_influence_weights_linear(struct More *m) {
    double xq = 0; MORE_NEED(more_scalar(m, 1, &xq)); MORE_NEED(more_alloc(m, m->n[0], 0));
    return rm_interp_influence_weights_linear(m->a[0], m->n[0], xq, m->out, m->nout, NULL);
}
static int32_t op_influence_weights_cubic(struct More *m) {
    double xq = 0; rm_interp_end end = {0, 0, 0}; MORE_NEED(more_end(m, 1, &end)); MORE_NEED(more_scalar(m, 2, &xq));
    MORE_NEED(more_alloc(m, m->n[0], 3 * m->n[0]));
    return rm_interp_influence_weights_cubic(m->a[0], m->n[0], end, xq, m->out, m->nout, m->work, m->nwork, NULL);
}
/* Values with a standard deviation: the result is value, std_dev (and a note, 1 when the slope rule switches, for PCHIP and Akima). */
static int32_t op_linear_u(struct More *m) {
    double xq = 0; MORE_NEED(more_scalar(m, 3, &xq)); MORE_NEED(more_alloc(m, 2, 0));
    return rm_interp_linear_u(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], xq, m->out, NULL);
}
static int32_t op_linear_u_cov(struct More *m) {
    double xq = 0; MORE_NEED(more_scalar(m, 3, &xq)); MORE_NEED(more_alloc(m, 2, 0));
    return rm_interp_linear_u_cov(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], xq, m->out, NULL);
}
static int32_t op_linear_u_xq(struct More *m) {
    double xq = 0; double uxq = 0; MORE_NEED(more_scalar(m, 3, &xq)); MORE_NEED(more_scalar(m, 4, &uxq)); MORE_NEED(more_alloc(m, 2, 0));
    return rm_interp_linear_u_xq(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], xq, uxq, m->out, NULL);
}
static int32_t op_covariance_between_linear(struct More *m) {
    double q1 = 0; double q2 = 0; MORE_NEED(more_scalar(m, 2, &q1)); MORE_NEED(more_scalar(m, 3, &q2)); MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_covariance_between_linear(m->a[0], m->n[0], m->a[1], m->n[1], q1, q2, m->out, NULL);
}
static int32_t op_cubic_u(struct More *m) {
    double xq = 0; rm_interp_end end = {0, 0, 0}; MORE_NEED(more_end(m, 3, &end)); MORE_NEED(more_scalar(m, 4, &xq));
    MORE_NEED(more_alloc(m, 2, 4 * m->n[0]));
    return rm_interp_cubic_u(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], end, xq, m->work, m->nwork, m->out, NULL);
}
static int32_t op_cubic_u_cov(struct More *m) {
    double xq = 0; rm_interp_end end = {0, 0, 0}; MORE_NEED(more_end(m, 3, &end)); MORE_NEED(more_scalar(m, 4, &xq));
    MORE_NEED(more_alloc(m, 2, 4 * m->n[0]));
    return rm_interp_cubic_u_cov(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], end, xq, m->work, m->nwork, m->out, NULL);
}
static int32_t op_cubic_u_xq(struct More *m) {
    double xq = 0; double uxq = 0; rm_interp_end end = {0, 0, 0};
    MORE_NEED(more_end(m, 3, &end)); MORE_NEED(more_scalar(m, 4, &xq)); MORE_NEED(more_scalar(m, 5, &uxq)); MORE_NEED(more_alloc(m, 2, 4 * m->n[0]));
    return rm_interp_cubic_u_xq(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], end, xq, uxq, m->work, m->nwork, m->out, NULL);
}
static int32_t op_covariance_between_cubic(struct More *m) {
    double q1 = 0; double q2 = 0; rm_interp_end end = {0, 0, 0};
    MORE_NEED(more_end(m, 2, &end)); MORE_NEED(more_scalar(m, 3, &q1)); MORE_NEED(more_scalar(m, 4, &q2)); MORE_NEED(more_alloc(m, 1, 5 * m->n[0]));
    return rm_interp_covariance_between_cubic(m->a[0], m->n[0], m->a[1], m->n[1], end, q1, q2, m->work, m->nwork, m->out, NULL);
}
static int32_t op_pchip_u(struct More *m) {
    double xq = 0; int32_t sw = 0; MORE_NEED(more_scalar(m, 3, &xq)); MORE_NEED(more_alloc(m, 3, 3 * m->n[0]));
    int32_t status = rm_interp_pchip_u(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], xq, m->work, m->nwork, m->out, &sw, NULL);
    m->out[2] = (double)sw; return status;
}
static int32_t op_pchip_u_xq(struct More *m) {
    double xq = 0; double uxq = 0; int32_t sw = 0; MORE_NEED(more_scalar(m, 3, &xq)); MORE_NEED(more_scalar(m, 4, &uxq)); MORE_NEED(more_alloc(m, 3, 3 * m->n[0]));
    int32_t status = rm_interp_pchip_u_xq(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], xq, uxq, m->work, m->nwork, m->out, &sw, NULL);
    m->out[2] = (double)sw; return status;
}
static int32_t op_akima_u(struct More *m) {
    double xq = 0; int32_t sw = 0; MORE_NEED(more_scalar(m, 3, &xq)); MORE_NEED(more_alloc(m, 3, 3 * m->n[0]));
    int32_t status = rm_interp_akima_u(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], xq, m->work, m->nwork, m->out, &sw, NULL);
    m->out[2] = (double)sw; return status;
}
static int32_t op_akima_u_xq(struct More *m) {
    double xq = 0; double uxq = 0; int32_t sw = 0; MORE_NEED(more_scalar(m, 3, &xq)); MORE_NEED(more_scalar(m, 4, &uxq)); MORE_NEED(more_alloc(m, 3, 3 * m->n[0]));
    int32_t status = rm_interp_akima_u_xq(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], xq, uxq, m->work, m->nwork, m->out, &sw, NULL);
    m->out[2] = (double)sw; return status;
}
/* Curves: x, y, [d,] limits or point, extrapolate. */
static int32_t op_linear_eval(struct More *m) {
    double t = 0; int32_t ext = 0; MORE_NEED(more_scalar(m, 2, &t)); MORE_NEED(more_flag(m, 3, &ext)); MORE_NEED(more_alloc(m, 2, 0));
    rm_interp_curve c = {m->a[0], m->a[1], NULL, m->n[0], ext}; if (m->n[1] != m->n[0]) { return RM_INTERP_LENGTH_MISMATCH; }
    return rm_interp_linear_eval(&c, t, m->out, NULL);
}
static int32_t op_cubic_eval(struct More *m) {
    double t = 0; int32_t ext = 0; MORE_NEED(more_scalar(m, 3, &t)); MORE_NEED(more_flag(m, 4, &ext)); MORE_NEED(more_alloc(m, 3, 0));
    rm_interp_curve c = {m->a[0], m->a[1], m->a[2], m->n[0], ext}; if (m->n[1] != m->n[0] || m->n[2] != m->n[0]) { return RM_INTERP_LENGTH_MISMATCH; }
    return rm_interp_cubic_eval(&c, t, m->out, NULL);
}
static int32_t op_linear_integral(struct More *m) {
    double lo = 0; double hi = 0; int32_t ext = 0; MORE_NEED(more_scalar(m, 2, &lo)); MORE_NEED(more_scalar(m, 3, &hi)); MORE_NEED(more_flag(m, 4, &ext)); MORE_NEED(more_alloc(m, 1, 0));
    rm_interp_curve c = {m->a[0], m->a[1], NULL, m->n[0], ext}; if (m->n[1] != m->n[0]) { return RM_INTERP_LENGTH_MISMATCH; }
    return rm_interp_linear_integral(&c, lo, hi, m->out, NULL);
}
static int32_t op_cubic_integral(struct More *m) {
    double lo = 0; double hi = 0; int32_t ext = 0; MORE_NEED(more_scalar(m, 3, &lo)); MORE_NEED(more_scalar(m, 4, &hi)); MORE_NEED(more_flag(m, 5, &ext)); MORE_NEED(more_alloc(m, 1, 0));
    rm_interp_curve c = {m->a[0], m->a[1], m->a[2], m->n[0], ext}; if (m->n[1] != m->n[0] || m->n[2] != m->n[0]) { return RM_INTERP_LENGTH_MISMATCH; }
    return rm_interp_cubic_integral(&c, lo, hi, m->out, NULL);
}
/* Grids in 3 and more dimensions. axes: every axis one after the other; lens: the length of each axis (1 to 8 numbers). */
static int32_t axis_lengths(const struct More *m, size_t i, size_t *len) {
    if (m->n[i] > 8) { return RM_INTERP_INVALID_INPUT; }
    for (size_t j = 0; j < m->n[i]; ++j) { MORE_NEED(count_value(m->a[i][j], &len[j]) ? RM_INTERP_OK : RM_INTERP_INVALID_INPUT); }
    return RM_INTERP_OK;
}
static int32_t op_linear_nd(struct More *m) {
    size_t len[8] = {0}; int32_t out_rule = 0; MORE_NEED(axis_lengths(m, 1, len)); MORE_NEED(more_flag(m, 4, &out_rule)); MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_linear_nd(m->a[0], len, m->n[1], m->a[2], m->n[2], m->a[3], m->n[3], out_rule, m->out, NULL);
}
/* The result is the value followed by the partial derivatives. */
static int32_t op_linear_nd_grad(struct More *m) {
    size_t len[8] = {0}; int32_t out_rule = 0; MORE_NEED(axis_lengths(m, 1, len)); MORE_NEED(more_flag(m, 4, &out_rule)); MORE_NEED(more_alloc(m, 1 + m->n[1], 0));
    return rm_interp_linear_nd_grad(m->a[0], len, m->n[1], m->a[2], m->n[2], m->a[3], m->n[3], out_rule, m->out, m->out + 1, m->n[1], NULL);
}
static int32_t op_nearest_nd(struct More *m) {
    size_t len[8] = {0}; int32_t out_rule = 0; MORE_NEED(axis_lengths(m, 1, len)); MORE_NEED(more_flag(m, 4, &out_rule)); MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_nearest_nd(m->a[0], len, m->n[1], m->a[2], m->n[2], m->a[3], m->n[3], out_rule, m->out, NULL);
}
static int32_t op_linear3(struct More *m) {
    int32_t out_rule = 0; MORE_NEED(more_flag(m, 5, &out_rule)); MORE_NEED(more_alloc(m, 4, 0));
    return rm_interp_linear3(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], m->a[3], m->n[3], m->a[4], out_rule, m->out, NULL);
}
static int32_t op_tricubic_slopes(struct More *m) {
    size_t big = m->n[0] > m->n[1] ? m->n[0] : m->n[1]; if (m->n[2] > big) { big = m->n[2]; }
    MORE_NEED(more_alloc(m, rm_interp_tricubic_slopes_len(m->n[0], m->n[1], m->n[2]), 3 * big));
    return rm_interp_tricubic_slopes(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], m->a[3], m->n[3], m->work, m->nwork, m->out, m->nout, NULL);
}
static int32_t op_tricubic(struct More *m) {
    int32_t out_rule = 0; MORE_NEED(more_flag(m, 6, &out_rule)); MORE_NEED(more_alloc(m, 4, 0));
    return rm_interp_tricubic(m->a[0], m->n[0], m->a[1], m->n[1], m->a[2], m->n[2], m->a[3], m->n[3], m->a[4], m->n[4], m->a[5], out_rule, m->out, NULL);
}
/* Scattered points: kernel 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric; dim 1 to 3; pts point by point.
 * The fit returns the coefficients followed by the condition estimate. */
static int32_t scatter_kernel(const struct More *m, int32_t *kernel, size_t *dim) {
    size_t k = 0; MORE_NEED(more_count(m, 0, &k)); MORE_NEED(more_count(m, 1, dim));
    if (k > 3 || *dim < 1 || *dim > 3) { return RM_INTERP_INVALID_INPUT; }
    *kernel = (int32_t)k; return RM_INTERP_OK;
}
static int32_t op_rbf_fit(struct More *m) {
    int32_t kernel = 0; size_t dim = 0; double shape = 0; double smooth = 0;
    MORE_NEED(scatter_kernel(m, &kernel, &dim)); MORE_NEED(more_scalar(m, 4, &shape)); MORE_NEED(more_scalar(m, 5, &smooth));
    size_t n = m->n[3]; if (n == 0 || n > 4096 || m->n[2] != n * dim) { return m->n[2] != n * dim ? RM_INTERP_LENGTH_MISMATCH : RM_INTERP_INVALID_INPUT; }
    size_t ncoef = rm_interp_rbf_coef_len(kernel, dim, n);
    MORE_NEED(more_alloc(m, ncoef + 1, rm_interp_rbf_work_len(kernel, dim, n)));
    return rm_interp_rbf_fit(kernel, dim, m->a[2], m->a[3], n, shape, smooth, m->work, m->nwork, m->out, ncoef, m->out + ncoef, NULL);
}
static int32_t op_rbf_value(struct More *m) {
    int32_t kernel = 0; size_t dim = 0; double shape = 0; MORE_NEED(scatter_kernel(m, &kernel, &dim)); MORE_NEED(more_scalar(m, 4, &shape));
    if (m->n[2] % dim != 0) { return RM_INTERP_LENGTH_MISMATCH; }
    MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_rbf_value(kernel, dim, m->a[2], m->n[2] / dim, m->a[3], m->n[3], shape, m->a[5], m->out, NULL);
}
static int32_t op_idw_value(struct More *m) {
    size_t dim = 0; size_t power = 0; MORE_NEED(more_count(m, 0, &dim)); MORE_NEED(more_count(m, 3, &power));
    if (dim < 1 || dim > 3 || power < 1 || power > 64) { return RM_INTERP_INVALID_INPUT; }
    if (m->n[1] != m->n[2] * dim || m->n[4] != dim) { return RM_INTERP_LENGTH_MISMATCH; }
    MORE_NEED(more_alloc(m, 1, 0));
    return rm_interp_idw_value(dim, m->a[1], m->a[2], m->n[2], (uint32_t)power, m->a[4], m->out, NULL);
}
static XLOPER12 *more(MoreOp op, XLOPER12 **inputs, size_t count) {
    struct More m; memset(&m, 0, sizeof(m)); int32_t status = RM_INTERP_OK;
    for (size_t i = 0; i < count && status == 0; ++i) { status = numbers(inputs[i], &m.a[i], &m.n[i]); }
    if (status == 0) { status = op(&m); }
    XLOPER12 *answer;
    if (status == 0 && m.shown == 1) { answer = result(0, m.out[0]); } else { answer = vector_result(status, m.out, m.shown); }
    free(m.out); free(m.work); for (size_t i = 0; i < count; ++i) { free(m.a[i]); } return answer;
}
#define MORE_FN(fn, ...) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(__VA_ARGS__)
#define ANY1(fn) MORE_FN(fn, XLOPER12 *a); MORE_FN(fn, XLOPER12 *a) { XLOPER12 *v[] = {a}; return more(op_##fn, v, 1); }
#define ANY2(fn) MORE_FN(fn, XLOPER12 *a, XLOPER12 *b); MORE_FN(fn, XLOPER12 *a, XLOPER12 *b) { XLOPER12 *v[] = {a, b}; return more(op_##fn, v, 2); }
#define ANY3(fn) MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c); MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c) { XLOPER12 *v[] = {a, b, c}; return more(op_##fn, v, 3); }
#define ANY4(fn) MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d); \
    MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d) { XLOPER12 *v[] = {a, b, c, d}; return more(op_##fn, v, 4); }
#define ANY5(fn) MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e); \
    MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e) { XLOPER12 *v[] = {a, b, c, d, e}; return more(op_##fn, v, 5); }
#define ANY6(fn) MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, XLOPER12 *f); \
    MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, XLOPER12 *f) { XLOPER12 *v[] = {a, b, c, d, e, f}; return more(op_##fn, v, 6); }
#define ANY7(fn) MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, XLOPER12 *f, XLOPER12 *g); \
    MORE_FN(fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, XLOPER12 *f, XLOPER12 *g) { XLOPER12 *v[] = {a, b, c, d, e, f, g}; return more(op_##fn, v, 7); }
