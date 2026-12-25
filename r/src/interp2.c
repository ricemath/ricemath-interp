/* .Call wrappers for the AAA, finite-difference, uncertainty, grid and scattered functions of the C library. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_interp.h"

SEXP rm_r_result(int32_t st, const rm_interp_error_detail *d, SEXP value);

static const double *dp(SEXP s) { return s == R_NilValue ? NULL : REAL(s); }
static size_t len(SEXP s) { return s == R_NilValue ? 0 : (size_t)XLENGTH(s); }
static SEXP rv(size_t n) { return allocVector(REALSXP, (R_xlen_t)n); }
/* A length from a work-length function: SIZE_MAX or a huge value means a bad input; give 0 and let the core refuse. */
static size_t cap(size_t n) { return n > ((size_t)1 << 28) ? 0 : n; }

/* op 0 fit (z, f, tol, maxdeg), op 1 eval (fit, xq in z). */
SEXP rm_r_aaa(SEXP op, SEXP z, SEXP f, SEXP tol, SEXP maxdeg, SEXP fit)
{
    rm_interp_error_detail det;
    size_t md = (size_t)asInteger(maxdeg), n = len(z), m = 0;
    int32_t st;
    memset(&det, 0, sizeof det);
    if (asInteger(op) == 1) {
        double out = 0;
        st = rm_interp_aaa_eval(dp(fit), len(fit), asReal(z), &out, &det);
        return rm_r_result(st, &det, ScalarReal(out));
    } else {
        size_t nout = md >= 1 && md <= 60 ? 3 * md : 0, nw = cap(rm_interp_aaa_work_len(n, md));
        SEXP out = PROTECT(rv(nout)), res;
        double *work = (double *)R_alloc(nw ? nw : 1, sizeof(double));
        st = rm_interp_aaa_fit(dp(z), dp(f), n, asReal(tol), md, REAL(out), nout, work, nw, &m, &det);
        if (st == RM_INTERP_OK) {
            res = PROTECT(rv(3 * m));
            memcpy(REAL(res), REAL(out), 3 * m * sizeof(double));
        } else {
            res = PROTECT(rv(0));
        }
        UNPROTECT(2);
        return rm_r_result(st, &det, res);
    }
}

/* op 0 fd_weights (x0, nodes, order), 1 all orders, 2 stencil (order, accuracy, kind), 3 sampled (x, y, order, points),
 * 4 at (x, y, xq, order, points), 5 sampled_u (as 3 with u), 6 at_u, 7 noise_gain (x = weights).
 * a: x0 / xq; i1, i2, i3: integer arguments. */
SEXP rm_r_fd(SEXP op, SEXP x, SEXP y, SEXP u, SEXP a, SEXP i1, SEXP i2, SEXP i3)
{
    rm_interp_error_detail det;
    size_t nx = len(x), o1 = (size_t)asInteger(i1), o2 = (size_t)asInteger(i2);
    double one = 0;
    int32_t st;
    SEXP out, out_u;
    memset(&det, 0, sizeof det);
    switch (asInteger(op)) {
    case 0: {
        size_t nw = nx + 1;
        double *work = (double *)R_alloc(nw * (o1 + 2), sizeof(double));
        out = PROTECT(rv(nx));
        st = rm_interp_fd_weights(asReal(a), dp(x), nx, o1, REAL(out), nx, work, nw * (o1 + 2), &det);
        UNPROTECT(1);
        return rm_r_result(st, &det, out);
    }
    case 1: {
        size_t no = nx * (o1 + 1);
        out = PROTECT(rv(no));
        st = rm_interp_fd_weights_all_orders(asReal(a), dp(x), nx, o1, REAL(out), no, &det);
        UNPROTECT(1);
        return rm_r_result(st, &det, out);
    }
    case 2: {
        size_t cnt = 0, no = 4 * (o1 + o2) + 8;
        SEXP res;
        out = PROTECT(rv(no));
        st = rm_interp_fd_stencil_uniform(o1, o2, asInteger(i3), REAL(out), no, &cnt, &det);
        res = PROTECT(rv(st == RM_INTERP_OK ? cnt : 0));
        if (st == RM_INTERP_OK) memcpy(REAL(res), REAL(out), cnt * sizeof(double));
        UNPROTECT(2);
        return rm_r_result(st, &det, res);
    }
    case 3:
        out = PROTECT(rv(nx));
        st = rm_interp_derivative_sampled(dp(x), nx, dp(y), len(y), o1, o2, REAL(out), nx, &det);
        UNPROTECT(1);
        return rm_r_result(st, &det, out);
    case 4:
        st = rm_interp_derivative_at(dp(x), nx, dp(y), len(y), asReal(a), o1, o2, &one, &det);
        return rm_r_result(st, &det, ScalarReal(one));
    case 5: {
        const char *nm[] = {"value", "uncertainty"};
        SEXP vals[2], lst, names;
        out = PROTECT(rv(nx));
        out_u = PROTECT(rv(nx));
        st = rm_interp_derivative_sampled_u(dp(x), nx, dp(y), len(y), dp(u), len(u), o1, o2, REAL(out), nx, REAL(out_u), nx,
                                            &det);
        vals[0] = out;
        vals[1] = out_u;
        lst = PROTECT(allocVector(VECSXP, 2));
        names = PROTECT(allocVector(STRSXP, 2));
        for (int i = 0; i < 2; i++) {
            SET_VECTOR_ELT(lst, i, vals[i]);
            SET_STRING_ELT(names, i, mkChar(nm[i]));
        }
        setAttrib(lst, R_NamesSymbol, names);
        UNPROTECT(4);
        return rm_r_result(st, &det, lst);
    }
    case 6: {
        double o2v[2] = {0, 0};
        (void)o2v;
        out = PROTECT(rv(2));
        st = rm_interp_derivative_at_u(dp(x), nx, dp(y), len(y), dp(u), len(u), asReal(a), o1, o2, REAL(out), &det);
        UNPROTECT(1);
        return rm_r_result(st, &det, out);
    }
    default:
        st = rm_interp_noise_gain(dp(x), nx, &one, &det);
        return rm_r_result(st, &det, ScalarReal(one));
    }
}

/* Values with uncertainty, covariance and influence weights.
 * op: 0 linear_u, 1 linear_u_cov, 2 linear_u_xq, 3 cov_between_linear, 4 cubic_u, 5 cubic_u_cov, 6 cubic_u_xq,
 * 7 cov_between_cubic, 8 pchip_u, 9 pchip_u_xq, 10 akima_u, 11 akima_u_xq, 12 influence_linear, 13 influence_cubic.
 * u: uncertainties or the covariance matrix; q: c(xq, u_xq or xq2); e: c(kind, left, right). */
SEXP rm_r_unc(SEXP op, SEXP x, SEXP y, SEXP u, SEXP q, SEXP e)
{
    rm_interp_error_detail det;
    size_t nx = len(x), ny = len(y), nu = len(u), nwk = 5 * nx + 8;
    rm_interp_end end;
    double *work = (double *)R_alloc(nwk, sizeof(double));
    double o[2] = {0, 0}, xq = REAL(q)[0], q2 = XLENGTH(q) > 1 ? REAL(q)[1] : 0;
    int32_t st, sw = 0;
    int k = asInteger(op);
    SEXP res;
    memset(&det, 0, sizeof det);
    end.kind = (int32_t)REAL(e)[0];
    end.left = REAL(e)[1];
    end.right = REAL(e)[2];
    switch (k) {
    case 0: st = rm_interp_linear_u(dp(x), nx, dp(y), ny, dp(u), nu, xq, o, &det); break;
    case 1: st = rm_interp_linear_u_cov(dp(x), nx, dp(y), ny, dp(u), nu, xq, o, &det); break;
    case 2: st = rm_interp_linear_u_xq(dp(x), nx, dp(y), ny, dp(u), nu, xq, q2, o, &det); break;
    case 3: st = rm_interp_covariance_between_linear(dp(x), nx, dp(u), nu, xq, q2, o, &det); break;
    case 4: st = rm_interp_cubic_u(dp(x), nx, dp(y), ny, dp(u), nu, end, xq, work, nwk, o, &det); break;
    case 5: st = rm_interp_cubic_u_cov(dp(x), nx, dp(y), ny, dp(u), nu, end, xq, work, nwk, o, &det); break;
    case 6: st = rm_interp_cubic_u_xq(dp(x), nx, dp(y), ny, dp(u), nu, end, xq, q2, work, nwk, o, &det); break;
    case 7: st = rm_interp_covariance_between_cubic(dp(x), nx, dp(u), nu, end, xq, q2, work, nwk, o, &det); break;
    case 8: st = rm_interp_pchip_u(dp(x), nx, dp(y), ny, dp(u), nu, xq, work, nwk, o, &sw, &det); break;
    case 9: st = rm_interp_pchip_u_xq(dp(x), nx, dp(y), ny, dp(u), nu, xq, q2, work, nwk, o, &sw, &det); break;
    case 10: st = rm_interp_akima_u(dp(x), nx, dp(y), ny, dp(u), nu, xq, work, nwk, o, &sw, &det); break;
    case 11: st = rm_interp_akima_u_xq(dp(x), nx, dp(y), ny, dp(u), nu, xq, q2, work, nwk, o, &sw, &det); break;
    case 12:
        res = PROTECT(rv(nx));
        st = rm_interp_influence_weights_linear(dp(x), nx, xq, REAL(res), nx, &det);
        UNPROTECT(1);
        return rm_r_result(st, &det, res);
    default:
        res = PROTECT(rv(nx));
        st = rm_interp_influence_weights_cubic(dp(x), nx, end, xq, REAL(res), nx, work, nwk, &det);
        UNPROTECT(1);
        return rm_r_result(st, &det, res);
    }
    if (k == 3 || k == 7) return rm_r_result(st, &det, ScalarReal(o[0]));
    res = PROTECT(rv(2));
    REAL(res)[0] = o[0];
    REAL(res)[1] = o[1];
    if (k >= 8) setAttrib(res, install("rule_switch"), ScalarInteger(sw));
    UNPROTECT(1);
    return rm_r_result(st, &det, res);
}

/* Grids and scattered points.
 * op: 0 linear_nd, 1 linear_nd_grad, 2 nearest_nd, 3 linear3, 4 tricubic_slopes, 5 tricubic, 6 rbf_fit, 7 rbf_value, 8 idw.
 * axes: concatenated axes; alen: axis lengths (double); z: values (row-major) or points; p: point; s: slopes or coef;
 * i: integer arguments c(outside or kernel, dim or power); r: doubles c(shape, smoothing). */
SEXP rm_r_nd(SEXP op, SEXP axes, SEXP alen, SEXP z, SEXP p, SEXP s, SEXP iv, SEXP rv_)
{
    rm_interp_error_detail det;
    size_t nd = len(alen), i, nz = len(z), np = len(p), tot = 0;
    size_t al[8] = {0, 0, 0, 0, 0, 0, 0, 0}, a3[3] = {0, 0, 0};
    int k = asInteger(op), o = asInteger(iv), o2 = XLENGTH(iv) > 1 ? INTEGER(iv)[1] : 0;
    double one = 0;
    int32_t st;
    SEXP res;
    memset(&det, 0, sizeof det);
    if (nd > 8) nd = 8;
    for (i = 0; i < nd; i++) {
        al[i] = (size_t)REAL(alen)[i];
        tot += al[i];
        if (i < 3) a3[i] = al[i];
    }
    if (tot > len(axes)) tot = len(axes);
    if (k == 0 || k == 2) {
        st = k == 0 ? rm_interp_linear_nd(dp(axes), al, nd, dp(z), nz, dp(p), np, o, &one, &det)
                    : rm_interp_nearest_nd(dp(axes), al, nd, dp(z), nz, dp(p), np, o, &one, &det);
        return rm_r_result(st, &det, ScalarReal(one));
    }
    if (k == 1) {
        res = PROTECT(rv(nd + 1));
        st = rm_interp_linear_nd_grad(dp(axes), al, nd, dp(z), nz, dp(p), np, o, REAL(res), REAL(res) + 1, nd, &det);
        UNPROTECT(1);
        return rm_r_result(st, &det, res);
    }
    if (k >= 3 && k <= 5) {
        const double *x = dp(axes), *y = x ? x + a3[0] : NULL, *w = y ? y + a3[1] : NULL;
        if (nd != 3 || a3[0] + a3[1] + a3[2] > len(axes)) {
            /* the core checks the lengths; give it empty axes */
            x = y = w = NULL;
            a3[0] = a3[1] = a3[2] = 0;
        }
        if (k == 3) {
            res = PROTECT(rv(1));
            st = rm_interp_linear3(x, a3[0], y, a3[1], w, a3[2], dp(z), nz, dp(p), o, REAL(res), &det);
            UNPROTECT(1);
            return rm_r_result(st, &det, res);
        } else if (k == 4) {
            size_t ns = cap(rm_interp_tricubic_slopes_len(a3[0], a3[1], a3[2])), m = a3[0] > a3[1] ? a3[0] : a3[1];
            double *work;
            if (a3[2] > m) m = a3[2];
            work = (double *)R_alloc(3 * m + 3, sizeof(double));
            res = PROTECT(rv(ns));
            st = rm_interp_tricubic_slopes(x, a3[0], y, a3[1], w, a3[2], dp(z), nz, work, 3 * m + 3, REAL(res), ns, &det);
            UNPROTECT(1);
            return rm_r_result(st, &det, res);
        }
        res = PROTECT(rv(4));
        st = rm_interp_tricubic(x, a3[0], y, a3[1], w, a3[2], dp(z), nz, dp(s), len(s), dp(p), o, REAL(res), &det);
        UNPROTECT(1);
        return rm_r_result(st, &det, res);
    }
    {
        size_t dim = (size_t)o2, n = len(s);   /* s: the values y (fit, idw) or the coefficients (value) */
        if (k == 6) {
            size_t npt = dim ? nz / dim : 0, nwk = cap(rm_interp_rbf_work_len(o, dim, npt)),
                   nc = cap(rm_interp_rbf_coef_len(o, dim, npt));
            double *work = (double *)R_alloc(nwk ? nwk : 1, sizeof(double)), cond = 0;
            SEXP coef = PROTECT(rv(nc));
            st = rm_interp_rbf_fit(o, dim, dp(z), dp(s), n, REAL(rv_)[0], REAL(rv_)[1], work, nwk, REAL(coef), nc, &cond,
                                   &det);
            UNPROTECT(1);
            return rm_r_result(st, &det, coef);
        } else if (k == 7) {
            size_t npt = dim ? nz / dim : 0;
            st = rm_interp_rbf_value(o, dim, dp(z), npt, dp(s), n, REAL(rv_)[0], dp(p), &one, &det);
            return rm_r_result(st, &det, ScalarReal(one));
        }
        /* idw: o is the power (iv[0]), o2 the dimension */
        st = rm_interp_idw_value(dim, dp(z), dp(s), n, (uint32_t)(o < 0 ? 0 : o), dp(p), &one, &det);
        return rm_r_result(st, &det, ScalarReal(one));
    }
}

static const R_CallMethodDef calls2[] = {
    {"rm_r_aaa", (DL_FUNC)&rm_r_aaa, 6},
    {"rm_r_fd", (DL_FUNC)&rm_r_fd, 8},
    {"rm_r_unc", (DL_FUNC)&rm_r_unc, 6},
    {"rm_r_nd", (DL_FUNC)&rm_r_nd, 8},
    {NULL, NULL, 0}};

void rm_r_register2(DllInfo *dll) { R_registerRoutines(dll, NULL, calls2, NULL, NULL); }
