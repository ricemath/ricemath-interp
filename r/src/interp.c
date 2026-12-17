/* .Call wrappers for the C library of ricemath-interp (header ricemath_interp.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_interp.h"

/* Build list(code, kind, name, field, reason, value) from a status and its detail. */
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

SEXP rm_r_version(void) { return mkString(rm_interp_version()); }

static const R_CallMethodDef calls[] = {
    {"rm_r_slopes", (DL_FUNC)&rm_r_slopes, 6},
    {"rm_r_check", (DL_FUNC)&rm_r_check, 3},
    {"rm_r_curve", (DL_FUNC)&rm_r_curve, 7},
    {"rm_r_sorted", (DL_FUNC)&rm_r_sorted, 6},
    {"rm_r_grid", (DL_FUNC)&rm_r_grid, 8},
    {"rm_r_version", (DL_FUNC)&rm_r_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathinterp(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
