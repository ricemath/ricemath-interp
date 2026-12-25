/* .Call wrappers for the C library of ricemath-interp (header ricemath_interp.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_interp.h"

/* Build list(code, kind, name, field, reason, value) from a status and its detail. */
SEXP rm_r_result(int32_t st, const rm_interp_error_detail *d, SEXP value);
static SEXP make_result(int32_t st, const rm_interp_error_detail *d, SEXP value)
{
    const char *names[] = {"code", "kind", "name", "field", "reason", "value", ""};
    char field[sizeof d->field + 1], reason[sizeof d->reason + 1];
    SEXP res;
    memset(field, 0, sizeof field);
    memset(reason, 0, sizeof reason);
    if (st != RM_INTERP_OK) {
        memcpy(field, d->field, sizeof d->field);
        memcpy(reason, d->reason, sizeof d->reason);
    }
    PROTECT(value);
    PROTECT(res = mkNamed(VECSXP, names));
    SET_VECTOR_ELT(res, 0, ScalarInteger(st));
    SET_VECTOR_ELT(res, 1, ScalarInteger(rm_interp_error_kind(st)));
    SET_VECTOR_ELT(res, 2, mkString(rm_interp_status_name(rm_interp_error_kind(st))));
    SET_VECTOR_ELT(res, 3, mkString(field));
    SET_VECTOR_ELT(res, 4, mkString(reason));
    SET_VECTOR_ELT(res, 5, value);
    UNPROTECT(2);
    return res;
}

SEXP rm_r_result(int32_t st, const rm_interp_error_detail *d, SEXP value) { return make_result(st, d, value); }

static const double *dptr(SEXP s) { return s == R_NilValue ? NULL : REAL(s); }

/* kind: 0 cubic spline, 1 periodic, 2 pchip, 3 akima, 4 makima */
SEXP rm_r_slopes(SEXP kind, SEXP x, SEXP y, SEXP endkind, SEXP left, SEXP right)
{
    size_t n = (size_t)XLENGTH(x);
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    double *work = (double *)R_alloc(2 * n + 2, sizeof(double));
    rm_interp_error_detail det;
    rm_interp_end end;
    int32_t st;
    memset(&det, 0, sizeof det);
    end.kind = asInteger(endkind);
    end.left = asReal(left);
    end.right = asReal(right);
    switch (asInteger(kind)) {
    case 0: st = rm_interp_cubic_spline_slopes(REAL(x), REAL(y), n, end, work, REAL(out), &det); break;
    case 1: st = rm_interp_periodic_spline_slopes(REAL(x), REAL(y), n, work, REAL(out), &det); break;
    case 2: st = rm_interp_pchip_slopes(REAL(x), REAL(y), n, REAL(out), &det); break;
    case 3: st = rm_interp_akima_slopes(REAL(x), REAL(y), n, REAL(out), &det); break;
    default: st = rm_interp_makima_slopes(REAL(x), REAL(y), n, REAL(out), &det); break;
    }
    UNPROTECT(1);
    return make_result(st, &det, out);
}

/* op: 0 check_grid, 1 check_values, 2 find_interval (arg is min_points or the point) */
SEXP rm_r_check(SEXP op, SEXP x, SEXP arg)
{
    size_t n = (size_t)XLENGTH(x), idx = 0;
    rm_interp_error_detail det;
    int32_t st;
    memset(&det, 0, sizeof det);
    switch (asInteger(op)) {
    case 0: st = rm_interp_check_grid(REAL(x), n, (size_t)asReal(arg), &det); break;
    case 1: st = rm_interp_check_values(REAL(x), n, &det); break;
    default: st = rm_interp_find_interval(REAL(x), n, asReal(arg), &idx, &det); break;
    }
    return make_result(st, &det, ScalarReal((double)idx));
}

/* op: 0 linear eval, 1 linear integral, 2 cubic eval, 3 cubic integral */
SEXP rm_r_curve(SEXP op, SEXP x, SEXP y, SEXP d, SEXP ext, SEXP a, SEXP b)
{
    rm_interp_curve c;
    rm_interp_error_detail det;
    double out = 0;
    int32_t st;
    memset(&det, 0, sizeof det);
    c.x = REAL(x);
    c.y = REAL(y);
    c.d = dptr(d);
    c.n = (size_t)XLENGTH(x);
    c.extrapolate = asInteger(ext);
    switch (asInteger(op)) {
    case 0: st = rm_interp_linear_eval(&c, asReal(a), &out, &det); break;
    case 1: st = rm_interp_linear_integral(&c, asReal(a), asReal(b), &out, &det); break;
    case 2: st = rm_interp_cubic_eval(&c, asReal(a), &out, &det); break;
    default: st = rm_interp_cubic_integral(&c, asReal(a), asReal(b), &out, &det); break;
    }
    return make_result(st, &det, ScalarReal(out));
}

/* op: 0 linear, 1 cubic; t must be sorted */
SEXP rm_r_sorted(SEXP op, SEXP x, SEXP y, SEXP d, SEXP ext, SEXP t)
{
    rm_interp_curve c;
    rm_interp_error_detail det;
    size_t m = (size_t)XLENGTH(t);
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)m));
    int32_t st;
    memset(&det, 0, sizeof det);
    c.x = REAL(x);
    c.y = REAL(y);
    c.d = dptr(d);
    c.n = (size_t)XLENGTH(x);
    c.extrapolate = asInteger(ext);
    if (asInteger(op) == 0)
        st = rm_interp_linear_values_sorted(&c, REAL(t), m, REAL(out), &det);
    else
        st = rm_interp_cubic_values_sorted(&c, REAL(t), m, REAL(out), &det);
    UNPROTECT(1);
    return make_result(st, &det, out);
}

/* op: 0 bilinear, 1 bicubic slopes, 2 bicubic; z is row by row */
SEXP rm_r_grid(SEXP op, SEXP x, SEXP y, SEXP z, SEXP slopes, SEXP px, SEXP py, SEXP ext)
{
    rm_interp_grid2 g;
    rm_interp_error_detail det;
    size_t nx = (size_t)XLENGTH(x), ny = (size_t)XLENGTH(y);
    int o = asInteger(op);
    double one = 0;
    SEXP out;
    int32_t st;
    memset(&det, 0, sizeof det);
    g.x = REAL(x);
    g.nx = nx;
    g.y = REAL(y);
    g.ny = ny;
    g.z = REAL(z);
    if (o == 1) {
        size_t m = nx > ny ? nx : ny;
        double *work = (double *)R_alloc(3 * m + 3, sizeof(double));
        out = PROTECT(allocVector(REALSXP, (R_xlen_t)(3 * nx * ny)));
        st = rm_interp_bicubic_slopes(&g, work, REAL(out), &det);
        UNPROTECT(1);
        return make_result(st, &det, out);
    }
    if (o == 0)
        st = rm_interp_bilinear(&g, asReal(px), asReal(py), asInteger(ext), &one, &det);
    else
        st = rm_interp_bicubic(&g, REAL(slopes), asReal(px), asReal(py), asInteger(ext), &one, &det);
    return make_result(st, &det, ScalarReal(one));
}

/* Build a named list from names and values (all protected by the caller through PROTECT of the list). */
static SEXP named_list(const char *const *names, SEXP *vals, int n)
{
    SEXP res, nm;
    int i;
    PROTECT(res = allocVector(VECSXP, n));
    PROTECT(nm = allocVector(STRSXP, n));
    for (i = 0; i < n; i++) {
        SET_VECTOR_ELT(res, i, vals[i]);
        SET_STRING_ELT(nm, i, mkChar(names[i]));
    }
    setAttrib(res, R_NamesSymbol, nm);
    UNPROTECT(2);
    return res;
}

static SEXP vec_copy(const double *p, size_t n)
{
    SEXP v = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    if (n) memcpy(REAL(v), p, n * sizeof(double));
    UNPROTECT(1);
    return v;
}

/* op: 0 value, 1 derivative (order, ext), 2 integral (x is a, x2 is b) */
SEXP rm_r_bs_eval(SEXP op, SEXP t, SEXP c, SEXP k, SEXP x, SEXP x2, SEXP order, SEXP ext)
{
    rm_interp_error_detail det;
    double out = 0.0;
    size_t nt = (size_t)XLENGTH(t), nc = (size_t)XLENGTH(c), kk = (size_t)asInteger(k);
    int32_t st;
    memset(&det, 0, sizeof det);
    switch (asInteger(op)) {
    case 0: st = rm_interp_bspline_value(REAL(t), nt, REAL(c), nc, kk, asReal(x), &out, &det); break;
    case 1:
        st = rm_interp_bspline_derivative(REAL(t), nt, REAL(c), nc, kk, asReal(x), (size_t)asInteger(order),
                                          asInteger(ext), &out, &det);
        break;
    default: st = rm_interp_bspline_integral(REAL(t), nt, REAL(c), nc, kk, asReal(x), asReal(x2), &out, &det); break;
    }
    return make_result(st, &det, ScalarReal(out));
}

/* order < 0: basis values; otherwise values and derivatives of orders 0..order. Value: list(values, span). */
SEXP rm_r_bs_basis(SEXP t, SEXP k, SEXP x, SEXP order)
{
    rm_interp_error_detail det;
    size_t kk = (size_t)asInteger(k), len, span = 0;
    int ord = asInteger(order);
    const char *names[] = {"values", "span"};
    SEXP vals[2], out, lst;
    int32_t st;
    memset(&det, 0, sizeof det);
    len = ord < 0 ? kk + 1 : ((size_t)ord + 1) * (kk + 1);
    out = PROTECT(allocVector(REALSXP, (R_xlen_t)len));
    if (ord < 0)
        st = rm_interp_bspline_basis(REAL(t), (size_t)XLENGTH(t), kk, asReal(x), REAL(out), len, &span, &det);
    else
        st = rm_interp_bspline_basis_derivs(REAL(t), (size_t)XLENGTH(t), kk, asReal(x), (size_t)ord, REAL(out), len,
                                            &span, &det);
    vals[0] = out;
    vals[1] = ScalarInteger((int)span);
    PROTECT(vals[1]);
    lst = PROTECT(named_list(names, vals, 2));
    UNPROTECT(3);
    return make_result(st, &det, lst);
}

SEXP rm_r_bs_insert(SEXP t, SEXP c, SEXP k, SEXP x)
{
    rm_interp_error_detail det;
    size_t nt = (size_t)XLENGTH(t), nc = (size_t)XLENGTH(c);
    const char *names[] = {"t", "c"};
    SEXP vals[2], lst;
    int32_t st;
    memset(&det, 0, sizeof det);
    vals[0] = PROTECT(allocVector(REALSXP, (R_xlen_t)(nt + 1)));
    vals[1] = PROTECT(allocVector(REALSXP, (R_xlen_t)(nc + 1)));
    st = rm_interp_bspline_insert_knot(REAL(t), nt, REAL(c), nc, (size_t)asInteger(k), asReal(x), REAL(vals[0]),
                                       nt + 1, REAL(vals[1]), nc + 1, &det);
    lst = PROTECT(named_list(names, vals, 2));
    UNPROTECT(3);
    return make_result(st, &det, lst);
}

/* op: 0 interpolate_knots (t given), 1 interpolate (not-a-knot), 2 interpolate_end, 3 least_squares.
 * Value: list(t, c). */
SEXP rm_r_bs_fit(SEXP op, SEXP t, SEXP x, SEXP y, SEXP k, SEXP end, SEXP left, SEXP right)
{
    rm_interp_error_detail det;
    size_t n = (size_t)XLENGTH(x), kk = (size_t)asInteger(k), nt, nc, nw, nl = (size_t)XLENGTH(left);
    int o = asInteger(op), e = asInteger(end);
    const char *names[] = {"t", "c"};
    SEXP vals[2], lst;
    double *work;
    int32_t st;
    memset(&det, 0, sizeof det);
    if (o == 0 || o == 3) {
        nt = (size_t)XLENGTH(t);
        nc = nt > kk + 1 ? nt - kk - 1 : 0;
    } else if (o == 1 || e == 0) {
        nt = n + kk + 1;
        nc = n;
    } else {
        nt = n + 2 * kk;
        nc = n + kk > 1 ? n + kk - 1 : 0;
    }
    nw = rm_interp_bspline_work_len(nc, kk);
    work = (double *)R_alloc(nw ? nw : 1, sizeof(double));
    vals[0] = PROTECT(allocVector(REALSXP, (R_xlen_t)nt));
    vals[1] = PROTECT(allocVector(REALSXP, (R_xlen_t)nc));
    if (o == 0 || o == 3) {
        memcpy(REAL(vals[0]), REAL(t), nt * sizeof(double));
        st = o == 0 ? rm_interp_bspline_interpolate_knots(REAL(t), nt, REAL(x), REAL(y), n, kk, REAL(vals[1]), nc,
                                                          work, nw, &det)
                    : rm_interp_bspline_least_squares(REAL(t), nt, REAL(x), REAL(y), n, kk, REAL(vals[1]), nc, work,
                                                      nw, &det);
    } else if (o == 1) {
        st = rm_interp_bspline_interpolate(REAL(x), REAL(y), n, kk, REAL(vals[0]), nt, REAL(vals[1]), nc, work, nw,
                                           &det);
    } else {
        st = rm_interp_bspline_interpolate_end(REAL(x), REAL(y), n, kk, e, nl ? REAL(left) : NULL,
                                               nl ? REAL(right) : NULL, nl, REAL(vals[0]), nt, REAL(vals[1]), nc,
                                               work, nw, &det);
    }
    lst = PROTECT(named_list(names, vals, 2));
    UNPROTECT(3);
    return make_result(st, &det, lst);
}

/* op: 0 lambda, 1 sse (param is the target), 2 gcv. w is NULL or n weights. */
SEXP rm_r_smooth(SEXP op, SEXP x, SEXP y, SEXP w, SEXP param)
{
    rm_interp_error_detail det;
    size_t n = (size_t)XLENGTH(x), nw = rm_interp_smoothing_spline_work_len(n);
    const char *names[] = {"fit", "slopes", "lambda", "edf", "sse"};
    SEXP vals[5], lst;
    double info[3] = {0, 0, 0}, p = asReal(param);
    double *work = (double *)R_alloc(nw ? nw : 1, sizeof(double));
    const double *wp = dptr(w);
    int32_t st;
    memset(&det, 0, sizeof det);
    vals[0] = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    vals[1] = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    switch (asInteger(op)) {
    case 0: st = rm_interp_smoothing_spline_lambda(REAL(x), REAL(y), wp, n, p, REAL(vals[0]), REAL(vals[1]), work, nw, info, &det); break;
    case 1: st = rm_interp_smoothing_spline_sse(REAL(x), REAL(y), wp, n, p, REAL(vals[0]), REAL(vals[1]), work, nw, info, &det); break;
    default: st = rm_interp_smoothing_spline_gcv(REAL(x), REAL(y), wp, n, 0.0, REAL(vals[0]), REAL(vals[1]), work, nw, info, &det); break;
    }
    vals[2] = PROTECT(ScalarReal(info[0]));
    vals[3] = PROTECT(ScalarReal(info[1]));
    vals[4] = PROTECT(ScalarReal(info[2]));
    lst = PROTECT(named_list(names, vals, 5));
    UNPROTECT(6);
    return make_result(st, &det, lst);
}

/* op: 0 weights (x, d), 1 value, 2 derivative (x, y, w, t, ext), 3 one call (x, y, d, t, ext). */
SEXP rm_r_rational(SEXP op, SEXP x, SEXP y, SEXP w, SEXP d, SEXP t, SEXP ext)
{
    rm_interp_error_detail det;
    size_t n = (size_t)XLENGTH(x);
    double out = 0.0;
    int32_t st;
    SEXP res;
    memset(&det, 0, sizeof det);
    switch (asInteger(op)) {
    case 0:
        res = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
        st = rm_interp_floater_hormann_weights(REAL(x), n, (size_t)asInteger(d), REAL(res), &det);
        UNPROTECT(1);
        return make_result(st, &det, res);
    case 1:
        st = rm_interp_barycentric_rational_eval(REAL(x), REAL(y), REAL(w), n, asReal(t), asInteger(ext), &out, &det);
        break;
    case 2:
        st = rm_interp_barycentric_rational_derivative(REAL(x), REAL(y), REAL(w), n, asReal(t), asInteger(ext), &out,
                                                       &det);
        break;
    default: {
        double *work = (double *)R_alloc(n ? n : 1, sizeof(double));
        st = rm_interp_floater_hormann(REAL(x), REAL(y), n, (size_t)asInteger(d), work, asReal(t), asInteger(ext),
                                       &out, &det);
        break;
    }
    }
    return make_result(st, &det, ScalarReal(out));
}

SEXP rm_r_version(void) { return mkString(rm_interp_version()); }

SEXP rm_r_aaa(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_fd(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_unc(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_nd(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);

static const R_CallMethodDef calls[] = {
    {"rm_r_aaa", (DL_FUNC)&rm_r_aaa, 6},
    {"rm_r_fd", (DL_FUNC)&rm_r_fd, 8},
    {"rm_r_unc", (DL_FUNC)&rm_r_unc, 6},
    {"rm_r_nd", (DL_FUNC)&rm_r_nd, 8},
    {"rm_r_slopes", (DL_FUNC)&rm_r_slopes, 6},
    {"rm_r_check", (DL_FUNC)&rm_r_check, 3},
    {"rm_r_curve", (DL_FUNC)&rm_r_curve, 7},
    {"rm_r_sorted", (DL_FUNC)&rm_r_sorted, 6},
    {"rm_r_grid", (DL_FUNC)&rm_r_grid, 8},
    {"rm_r_bs_eval", (DL_FUNC)&rm_r_bs_eval, 8},
    {"rm_r_bs_basis", (DL_FUNC)&rm_r_bs_basis, 4},
    {"rm_r_bs_insert", (DL_FUNC)&rm_r_bs_insert, 4},
    {"rm_r_bs_fit", (DL_FUNC)&rm_r_bs_fit, 8},
    {"rm_r_smooth", (DL_FUNC)&rm_r_smooth, 5},
    {"rm_r_rational", (DL_FUNC)&rm_r_rational, 7},
    {"rm_r_version", (DL_FUNC)&rm_r_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathinterp(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
