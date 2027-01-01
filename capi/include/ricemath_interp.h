/* ricemath-interp C99 API.
 * Status: 0 ok, 1 too_few_points, 2 not_increasing, 3 not_finite,
 * 4 length_mismatch, 5 buffer_too_short, 6 invalid_input, 7 outside_grid,
 * 8 out_of_range, 9 null_pointer, 10 panic, 11 unknown_error.
 * Outside codes: 0 error, 1 evaluate the end piece.
 * End codes: 0 not-a-knot, 1 natural, 2 clamped, 3 second derivative.
 * End left/right are used only for codes 2 (slopes) and 3 (second derivatives).
 * Status 0 writes out. Other statuses leave scalar and point outputs unwritten
 * (two values for linear_eval; three for cubic_eval, bilinear and bicubic).
 * Slopes and work arrays are unspecified after an error. A batch writes values
 * before the bad point; later outputs are unwritten.
 * Required null pointers return kind 9, even for zero counts. Linear calls ignore d,
 * which may be null. Counts n, m, nx, ny determine every array length below;
 * callers supply live, aligned storage of those lengths. Writable arrays must
 * overlap no other array. Excessive counts or byte-length overflow return kind 6.
 * A failure code is kind + 256 * (position + 1), where position is the zero-based
 * C argument position, including output pointers; without an argument it is kind.
 * Decode kind with rm_interp_error_kind(code), position with (code >> 8) - 1
 * (-1 means absent), and name with rm_interp_error_kind_name(code).
 * Names x/y/d/n/extrapolate alias curve in curve calls; x/y/z/nx/ny alias grid
 * in grid calls. In check_values, y aliases v. The core name p aliases px when
 * px is nonfinite, otherwise py. Unmatched names have no position.
 * out_of_range always has no position, as do outside_grid, panic and unknown_error.
 * detail may be NULL. Otherwise it is aligned, writable, and overlaps no other
 * argument (not checked). Each call writes the whole struct once, never reading it:
 * all zero on success, error details on failure. Numeric fields are zero unless
 * their RM_INTERP_DETAIL_* bit is set. field preserves the core field name before
 * argument aliasing; field/reason are NUL-terminated UTF-8, zero-filled after text.
 * Each thread or task uses its own struct for each call in progress.
 * There is no stored error or mutable library state: decode a code on any thread.
 * Callers must synchronize any
 * arrays they share. Returned strings are static and must not be freed.
 */
#ifndef RICEMATH_INTERP_H
#define RICEMATH_INTERP_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

#define RM_INTERP_OK 0
#define RM_INTERP_TOO_FEW_POINTS 1
#define RM_INTERP_NOT_INCREASING 2
#define RM_INTERP_NOT_FINITE 3
#define RM_INTERP_LENGTH_MISMATCH 4
#define RM_INTERP_BUFFER_TOO_SHORT 5
#define RM_INTERP_INVALID_INPUT 6
#define RM_INTERP_OUTSIDE_GRID 7
#define RM_INTERP_OUT_OF_RANGE 8
#define RM_INTERP_NULL_POINTER 9
#define RM_INTERP_PANIC 10
#define RM_INTERP_UNKNOWN_ERROR 11
#define RM_INTERP_EXT_ERROR 0
#define RM_INTERP_EXT_END_PIECE 1
#define RM_INTERP_END_NOT_A_KNOT 0
#define RM_INTERP_END_NATURAL 1
#define RM_INTERP_END_CLAMPED 2
#define RM_INTERP_END_SECOND_DERIVATIVE 3

#define RM_INTERP_DETAIL_EXPECTED 1
#define RM_INTERP_DETAIL_FOUND 2
#define RM_INTERP_DETAIL_INDEX 4
#define RM_INTERP_DETAIL_EXPECTED_VALUE 8
#define RM_INTERP_DETAIL_FOUND_VALUE 16

typedef struct rm_interp_error_detail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} rm_interp_error_detail;

typedef struct rm_interp_curve {
    const double *x;
    const double *y;
    const double *d;
    size_t n;
    int32_t extrapolate;
} rm_interp_curve;
typedef struct rm_interp_end {
    int32_t kind;
    double left;
    double right;
} rm_interp_end;
typedef struct rm_interp_grid2 {
    const double *x;
    size_t nx;
    const double *y;
    size_t ny;
    const double *z;
} rm_interp_grid2;
typedef struct rm_interp_curve_f32 {
    const float *x;
    const float *y;
    const float *d;
    size_t n;
    int32_t extrapolate;
} rm_interp_curve_f32;
typedef struct rm_interp_end_f32 {
    int32_t kind;
    float left;
    float right;
} rm_interp_end_f32;
typedef struct rm_interp_grid2_f32 {
    const float *x;
    size_t nx;
    const float *y;
    size_t ny;
    const float *z;
} rm_interp_grid2_f32;

/* Slope routines (f64): x/y/d length n; work lengths stated per call. */
/* x/y/d/work: n each. */
int32_t rm_interp_cubic_spline_slopes(const double *x, const double *y, size_t n, rm_interp_end end, double *work, double *d, rm_interp_error_detail *detail);
/* x/y/d: n each; work: 2*n. */
int32_t rm_interp_periodic_spline_slopes(const double *x, const double *y, size_t n, double *work, double *d, rm_interp_error_detail *detail);
/* x/y/d: n each. */
int32_t rm_interp_pchip_slopes(const double *x, const double *y, size_t n, double *d, rm_interp_error_detail *detail);
/* x/y/d: n each. */
int32_t rm_interp_akima_slopes(const double *x, const double *y, size_t n, double *d, rm_interp_error_detail *detail);
/* x/y/d: n each. */
int32_t rm_interp_makima_slopes(const double *x, const double *y, size_t n, double *d, rm_interp_error_detail *detail);
/* Slope routines (f32). */
/* x/y/d/work: n each. */
int32_t rm_interp_cubic_spline_slopes_f32(const float *x, const float *y, size_t n, rm_interp_end_f32 end, float *work, float *d, rm_interp_error_detail *detail);
/* x/y/d: n each; work: 2*n. */
int32_t rm_interp_periodic_spline_slopes_f32(const float *x, const float *y, size_t n, float *work, float *d, rm_interp_error_detail *detail);
/* x/y/d: n each. */
int32_t rm_interp_pchip_slopes_f32(const float *x, const float *y, size_t n, float *d, rm_interp_error_detail *detail);
/* x/y/d: n each. */
int32_t rm_interp_akima_slopes_f32(const float *x, const float *y, size_t n, float *d, rm_interp_error_detail *detail);
/* x/y/d: n each. */
int32_t rm_interp_makima_slopes_f32(const float *x, const float *y, size_t n, float *d, rm_interp_error_detail *detail);

/* Grid checks (f64). */
/* x: n. */
int32_t rm_interp_check_grid(const double *x, size_t n, size_t min_points, rm_interp_error_detail *detail);
/* v: n. */
int32_t rm_interp_check_values(const double *v, size_t n, rm_interp_error_detail *detail);
/* x: n; out: one interval index. */
int32_t rm_interp_find_interval(const double *x, size_t n, double t, size_t *out, rm_interp_error_detail *detail);
/* Curves (f64). */
/* curve.x/y: n each; d ignored; out: 2 (value, derivative). */
int32_t rm_interp_linear_eval(const rm_interp_curve *curve, double t, double *out, rm_interp_error_detail *detail);
/* curve.x/y: n each; d ignored; out: 1. */
int32_t rm_interp_linear_integral(const rm_interp_curve *curve, double a, double b, double *out, rm_interp_error_detail *detail);
/* curve.x/y/d: n each; out: 3 (value, first and second derivatives). */
int32_t rm_interp_cubic_eval(const rm_interp_curve *curve, double t, double *out, rm_interp_error_detail *detail);
/* curve.x/y/d: n each; out: 1. */
int32_t rm_interp_cubic_integral(const rm_interp_curve *curve, double a, double b, double *out, rm_interp_error_detail *detail);
/* Grid checks (f32). */
/* x: n. */
int32_t rm_interp_check_grid_f32(const float *x, size_t n, size_t min_points, rm_interp_error_detail *detail);
/* v: n. */
int32_t rm_interp_check_values_f32(const float *v, size_t n, rm_interp_error_detail *detail);
/* x: n; out: one interval index. */
int32_t rm_interp_find_interval_f32(const float *x, size_t n, float t, size_t *out, rm_interp_error_detail *detail);
/* Curves (f32). */
/* curve.x/y: n each; d ignored; out: 2 (value, derivative). */
int32_t rm_interp_linear_eval_f32(const rm_interp_curve_f32 *curve, float t, float *out, rm_interp_error_detail *detail);
/* curve.x/y: n each; d ignored; out: 1. */
int32_t rm_interp_linear_integral_f32(const rm_interp_curve_f32 *curve, float a, float b, float *out, rm_interp_error_detail *detail);
/* curve.x/y/d: n each; out: 3 (value, first and second derivatives). */
int32_t rm_interp_cubic_eval_f32(const rm_interp_curve_f32 *curve, float t, float *out, rm_interp_error_detail *detail);
/* curve.x/y/d: n each; out: 1. */
int32_t rm_interp_cubic_integral_f32(const rm_interp_curve_f32 *curve, float a, float b, float *out, rm_interp_error_detail *detail);

/* Error decoding and names; strings are static. */
int32_t rm_interp_error_kind(int32_t code);
const char *rm_interp_error_kind_name(int32_t code);
const char *rm_interp_status_name(int32_t status);
const char *rm_interp_version(void);

/* Batch (f64). */
/* curve.x/y: n each; d ignored; t/out: m each; t must be sorted. */
int32_t rm_interp_linear_values_sorted(const rm_interp_curve *curve, const double *t, size_t m, double *out, rm_interp_error_detail *detail);
/* curve.x/y/d: n each; t/out: m each; t must be sorted. */
int32_t rm_interp_cubic_values_sorted(const rm_interp_curve *curve, const double *t, size_t m, double *out, rm_interp_error_detail *detail);
/* 2-D grids (f64): z[i*ny+j] corresponds to (x[i], y[j]). */
/* grid.x: nx; grid.y: ny; grid.z: nx*ny; out: 3 (value, dz/dx, dz/dy). */
int32_t rm_interp_bilinear(const rm_interp_grid2 *grid, double px, double py, int32_t extrapolate, double *out, rm_interp_error_detail *detail);
/* grid.x: nx; grid.y: ny; grid.z: nx*ny; work: 3*max(nx,ny); slopes: 3*nx*ny (zx,zy,zxy blocks). */
int32_t rm_interp_bicubic_slopes(const rm_interp_grid2 *grid, double *work, double *slopes, rm_interp_error_detail *detail);
/* grid.x: nx; grid.y: ny; grid.z: nx*ny; slopes: 3*nx*ny (zx,zy,zxy blocks); out: 3 (value, dz/dx, dz/dy). */
int32_t rm_interp_bicubic(const rm_interp_grid2 *grid, const double *slopes, double px, double py, int32_t extrapolate, double *out, rm_interp_error_detail *detail);
/* Batch (f32). */
/* curve.x/y: n each; d ignored; t/out: m each; t must be sorted. */
int32_t rm_interp_linear_values_sorted_f32(const rm_interp_curve_f32 *curve, const float *t, size_t m, float *out, rm_interp_error_detail *detail);
/* curve.x/y/d: n each; t/out: m each; t must be sorted. */
int32_t rm_interp_cubic_values_sorted_f32(const rm_interp_curve_f32 *curve, const float *t, size_t m, float *out, rm_interp_error_detail *detail);
/* 2-D grids (f32): z[i*ny+j] corresponds to (x[i], y[j]). */
/* grid.x: nx; grid.y: ny; grid.z: nx*ny; out: 3 (value, dz/dx, dz/dy). */
int32_t rm_interp_bilinear_f32(const rm_interp_grid2_f32 *grid, float px, float py, int32_t extrapolate, float *out, rm_interp_error_detail *detail);
/* grid.x: nx; grid.y: ny; grid.z: nx*ny; work: 3*max(nx,ny); slopes: 3*nx*ny (zx,zy,zxy blocks). */
int32_t rm_interp_bicubic_slopes_f32(const rm_interp_grid2_f32 *grid, float *work, float *slopes, rm_interp_error_detail *detail);
/* grid.x: nx; grid.y: ny; grid.z: nx*ny; slopes: 3*nx*ny (zx,zy,zxy blocks); out: 3 (value, dz/dx, dz/dy). */
int32_t rm_interp_bicubic_f32(const rm_interp_grid2_f32 *grid, const float *slopes, float px, float py, int32_t extrapolate, float *out, rm_interp_error_detail *detail);

/* Work lengths (no status). */
size_t rm_interp_bspline_work_len(size_t n_coef, size_t k);
size_t rm_interp_smoothing_spline_work_len(size_t n);
/* B-splines (double): every array has its own length. Status 0 writes the outputs. */
/* out: nout >= k+1; *span gets the span index. */
int32_t rm_interp_bspline_basis(const double *t, size_t nt, size_t k, double x, double *out, size_t nout, size_t *span, rm_interp_error_detail *detail);
/* out: nout >= (order+1)*(k+1), rows by derivative order. */
int32_t rm_interp_bspline_basis_derivs(const double *t, size_t nt, size_t k, double x, size_t order, double *out, size_t nout, size_t *span, rm_interp_error_detail *detail);
/* t: nt knots; c: nc = nt-k-1 coefficients; out: 1. */
int32_t rm_interp_bspline_value(const double *t, size_t nt, const double *c, size_t nc, size_t k, double x, double *out, rm_interp_error_detail *detail);
/* extrapolate: 0 error, 1 end piece; out: 1. */
int32_t rm_interp_bspline_derivative(const double *t, size_t nt, const double *c, size_t nc, size_t k, double x, size_t order, int32_t extrapolate, double *out, rm_interp_error_detail *detail);
/* out: 1. */
int32_t rm_interp_bspline_integral(const double *t, size_t nt, const double *c, size_t nc, size_t k, double a, double b, double *out, rm_interp_error_detail *detail);
/* t_out: nt+1; c_out: nc+1. */
int32_t rm_interp_bspline_insert_knot(const double *t, size_t nt, const double *c, size_t nc, size_t k, double x, double *t_out, size_t nt_out, double *c_out, size_t nc_out, rm_interp_error_detail *detail);
/* x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k). */
int32_t rm_interp_bspline_interpolate_knots(const double *t, size_t nt, const double *x, const double *y, size_t n, size_t k, double *c, size_t nc, double *work, size_t nwork, rm_interp_error_detail *detail);
/* x/y: n; t: n+k+1; c: n; work: nwork >= rm_interp_bspline_work_len(n, k). */
int32_t rm_interp_bspline_interpolate(const double *x, const double *y, size_t n, size_t k, double *t, size_t nt, double *c, size_t nc, double *work, size_t nwork, rm_interp_error_detail *detail);
/* end: 0 not-a-knot, 1 natural, 2 clamped (odd k). left/right: nend = (k-1)/2 values for end 2, else may be NULL with nend 0.
 * End 0: nt = n+k+1, nc = n. Ends 1 and 2: nt = n+2k, nc = n+k-1. work: >= rm_interp_bspline_work_len(nc, k). */
int32_t rm_interp_bspline_interpolate_end(const double *x, const double *y, size_t n, size_t k, int32_t end, const double *left, const double *right, size_t nend, double *t, size_t nt, double *c, size_t nc, double *work, size_t nwork, rm_interp_error_detail *detail);
/* x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k). */
int32_t rm_interp_bspline_least_squares(const double *t, size_t nt, const double *x, const double *y, size_t n, size_t k, double *c, size_t nc, double *work, size_t nwork, rm_interp_error_detail *detail);
/* Smoothing splines (double): x/y/fit/slopes: n; w: n or NULL (unit weights); work: nwork >= rm_interp_smoothing_spline_work_len(n); info: 3 (lambda, edf, sse). */
int32_t rm_interp_smoothing_spline_lambda(const double *x, const double *y, const double *w, size_t n, double lambda, double *fit, double *slopes, double *work, size_t nwork, double *info, rm_interp_error_detail *detail);
/* target: the weighted squared error to reach. */
int32_t rm_interp_smoothing_spline_sse(const double *x, const double *y, const double *w, size_t n, double target, double *fit, double *slopes, double *work, size_t nwork, double *info, rm_interp_error_detail *detail);
/* The argument ignored is unused: lambda is chosen by generalized cross-validation. */
int32_t rm_interp_smoothing_spline_gcv(const double *x, const double *y, const double *w, size_t n, double ignored, double *fit, double *slopes, double *work, size_t nwork, double *info, rm_interp_error_detail *detail);
/* B-splines (float): every array has its own length. Status 0 writes the outputs. */
/* out: nout >= k+1; *span gets the span index. */
int32_t rm_interp_bspline_basis_f32(const float *t, size_t nt, size_t k, float x, float *out, size_t nout, size_t *span, rm_interp_error_detail *detail);
/* out: nout >= (order+1)*(k+1), rows by derivative order. */
int32_t rm_interp_bspline_basis_derivs_f32(const float *t, size_t nt, size_t k, float x, size_t order, float *out, size_t nout, size_t *span, rm_interp_error_detail *detail);
/* t: nt knots; c: nc = nt-k-1 coefficients; out: 1. */
int32_t rm_interp_bspline_value_f32(const float *t, size_t nt, const float *c, size_t nc, size_t k, float x, float *out, rm_interp_error_detail *detail);
/* extrapolate: 0 error, 1 end piece; out: 1. */
int32_t rm_interp_bspline_derivative_f32(const float *t, size_t nt, const float *c, size_t nc, size_t k, float x, size_t order, int32_t extrapolate, float *out, rm_interp_error_detail *detail);
/* out: 1. */
int32_t rm_interp_bspline_integral_f32(const float *t, size_t nt, const float *c, size_t nc, size_t k, float a, float b, float *out, rm_interp_error_detail *detail);
/* t_out: nt+1; c_out: nc+1. */
int32_t rm_interp_bspline_insert_knot_f32(const float *t, size_t nt, const float *c, size_t nc, size_t k, float x, float *t_out, size_t nt_out, float *c_out, size_t nc_out, rm_interp_error_detail *detail);
/* x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k). */
int32_t rm_interp_bspline_interpolate_knots_f32(const float *t, size_t nt, const float *x, const float *y, size_t n, size_t k, float *c, size_t nc, float *work, size_t nwork, rm_interp_error_detail *detail);
/* x/y: n; t: n+k+1; c: n; work: nwork >= rm_interp_bspline_work_len(n, k). */
int32_t rm_interp_bspline_interpolate_f32(const float *x, const float *y, size_t n, size_t k, float *t, size_t nt, float *c, size_t nc, float *work, size_t nwork, rm_interp_error_detail *detail);
/* end: 0 not-a-knot, 1 natural, 2 clamped (odd k). left/right: nend = (k-1)/2 values for end 2, else may be NULL with nend 0.
 * End 0: nt = n+k+1, nc = n. Ends 1 and 2: nt = n+2k, nc = n+k-1. work: >= rm_interp_bspline_work_len(nc, k). */
int32_t rm_interp_bspline_interpolate_end_f32(const float *x, const float *y, size_t n, size_t k, int32_t end, const float *left, const float *right, size_t nend, float *t, size_t nt, float *c, size_t nc, float *work, size_t nwork, rm_interp_error_detail *detail);
/* x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k). */
int32_t rm_interp_bspline_least_squares_f32(const float *t, size_t nt, const float *x, const float *y, size_t n, size_t k, float *c, size_t nc, float *work, size_t nwork, rm_interp_error_detail *detail);
/* Smoothing splines (float): x/y/fit/slopes: n; w: n or NULL (unit weights); work: nwork >= rm_interp_smoothing_spline_work_len(n); info: 3 (lambda, edf, sse). */
int32_t rm_interp_smoothing_spline_lambda_f32(const float *x, const float *y, const float *w, size_t n, float lambda, float *fit, float *slopes, float *work, size_t nwork, float *info, rm_interp_error_detail *detail);
/* target: the weighted squared error to reach. */
int32_t rm_interp_smoothing_spline_sse_f32(const float *x, const float *y, const float *w, size_t n, float target, float *fit, float *slopes, float *work, size_t nwork, float *info, rm_interp_error_detail *detail);
/* The argument ignored is unused: lambda is chosen by generalized cross-validation. */
int32_t rm_interp_smoothing_spline_gcv_f32(const float *x, const float *y, const float *w, size_t n, float ignored, float *fit, float *slopes, float *work, size_t nwork, float *info, rm_interp_error_detail *detail);
/* AAA rational approximation. z/f: n real samples (z all different); out: nout >= 3*max_degree (1 to 60);
 * work: nwork >= rm_interp_aaa_work_len(n, max_degree); *m gets the support point count. out[0..3m] holds
 * the support points, their values and the weights; pass it with nfit = 3*m to the eval function. */
size_t rm_interp_aaa_work_len(size_t n, size_t max_degree);
int32_t rm_interp_aaa_fit(const double *z, const double *f, size_t n, double tolerance, size_t max_degree, double *out, size_t nout, double *work, size_t nwork, size_t *m, rm_interp_error_detail *detail);
int32_t rm_interp_aaa_eval(const double *fit, size_t nfit, double x, double *out, rm_interp_error_detail *detail);
int32_t rm_interp_aaa_fit_f32(const float *z, const float *f, size_t n, float tolerance, size_t max_degree, float *out, size_t nout, float *work, size_t nwork, size_t *m, rm_interp_error_detail *detail);
int32_t rm_interp_aaa_eval_f32(const float *fit, size_t nfit, float x, float *out, rm_interp_error_detail *detail);

/* Derivatives and values with uncertainty (double). Every array has its own length n_<name>; the core checks the length rules. Status 0 writes the outputs. */
/* Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values. */
int32_t rm_interp_fd_weights(double x0, const double *nodes, size_t n_nodes, size_t derivative_order, double *out, size_t n_out, double *work, size_t n_work, rm_interp_error_detail *detail);
/* Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m. */
int32_t rm_interp_fd_weights_all_orders(double x0, const double *nodes, size_t n_nodes, size_t max_order, double *out, size_t n_out, rm_interp_error_detail *detail);
/* Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of points. */
int32_t rm_interp_fd_stencil_uniform(size_t derivative_order, size_t accuracy_order, int32_t kind, double *out, size_t n_out, size_t *count, rm_interp_error_detail *detail);
/* Derivative of sampled data at every sample: out has n_x values. */
int32_t rm_interp_derivative_sampled(const double *x, size_t n_x, const double *y, size_t n_y, size_t derivative_order, size_t points, double *out, size_t n_out, rm_interp_error_detail *detail);
/* Derivative of sampled data at xq (inside the data); out: 1 value. */
int32_t rm_interp_derivative_at(const double *x, size_t n_x, const double *y, size_t n_y, double xq, size_t derivative_order, size_t points, double *out, rm_interp_error_detail *detail);
/* Derivative and its uncertainty at every sample: out and out_u have n_x values. */
int32_t rm_interp_derivative_sampled_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, size_t derivative_order, size_t points, double *out, size_t n_out, double *out_u, size_t n_out_u, rm_interp_error_detail *detail);
/* Derivative and its uncertainty at xq; out: 2 values (value, uncertainty). */
int32_t rm_interp_derivative_at_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, size_t derivative_order, size_t points, double *out, rm_interp_error_detail *detail);
/* Noise gain sqrt(sum w^2) of a weight table; out: 1 value. */
int32_t rm_interp_noise_gain(const double *weights, size_t n_weights, double *out, rm_interp_error_detail *detail);
/* Weights of the table values for linear interpolation at xq: out has n_x values. */
int32_t rm_interp_influence_weights_linear(const double *x, size_t n_x, double xq, double *out, size_t n_out, rm_interp_error_detail *detail);
/* Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x. */
int32_t rm_interp_influence_weights_cubic(const double *x, size_t n_x, rm_interp_end end, double xq, double *out, size_t n_out, double *work, size_t n_work, rm_interp_error_detail *detail);
/* Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty). */
int32_t rm_interp_linear_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double *out, rm_interp_error_detail *detail);
/* Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values. */
int32_t rm_interp_linear_u_cov(const double *x, size_t n_x, const double *y, size_t n_y, const double *cov, size_t n_cov, double xq, double *out, rm_interp_error_detail *detail);
/* Linear interpolation with uncertainty of the table and of xq; out: 2 values. */
int32_t rm_interp_linear_u_xq(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double u_xq, double *out, rm_interp_error_detail *detail);
/* Covariance of the linear values at xq1 and xq2; out: 1 value. */
int32_t rm_interp_covariance_between_linear(const double *x, size_t n_x, const double *u_y, size_t n_u_y, double xq1, double xq2, double *out, rm_interp_error_detail *detail);
/* Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values. */
int32_t rm_interp_cubic_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, rm_interp_end end, double xq, double *work, size_t n_work, double *out, rm_interp_error_detail *detail);
/* Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values. */
int32_t rm_interp_cubic_u_cov(const double *x, size_t n_x, const double *y, size_t n_y, const double *cov, size_t n_cov, rm_interp_end end, double xq, double *work, size_t n_work, double *out, rm_interp_error_detail *detail);
/* Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values. */
int32_t rm_interp_cubic_u_xq(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, rm_interp_end end, double xq, double u_xq, double *work, size_t n_work, double *out, rm_interp_error_detail *detail);
/* Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value. */
int32_t rm_interp_covariance_between_cubic(const double *x, size_t n_x, const double *u_y, size_t n_u_y, rm_interp_end end, double xq1, double xq2, double *work, size_t n_work, double *out, rm_interp_error_detail *detail);
/* PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches. */
int32_t rm_interp_pchip_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double *work, size_t n_work, double *out, int32_t *rule_switch, rm_interp_error_detail *detail);
/* PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u. */
int32_t rm_interp_pchip_u_xq(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double u_xq, double *work, size_t n_work, double *out, int32_t *rule_switch, rm_interp_error_detail *detail);
/* Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches. */
int32_t rm_interp_akima_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double *work, size_t n_work, double *out, int32_t *rule_switch, rm_interp_error_detail *detail);
/* Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u. */
int32_t rm_interp_akima_u_xq(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double u_xq, double *work, size_t n_work, double *out, int32_t *rule_switch, rm_interp_error_detail *detail);
/* Derivatives and values with uncertainty (float). Every array has its own length n_<name>; the core checks the length rules. Status 0 writes the outputs. */
/* Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values. */
int32_t rm_interp_fd_weights_f32(float x0, const float *nodes, size_t n_nodes, size_t derivative_order, float *out, size_t n_out, float *work, size_t n_work, rm_interp_error_detail *detail);
/* Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m. */
int32_t rm_interp_fd_weights_all_orders_f32(float x0, const float *nodes, size_t n_nodes, size_t max_order, float *out, size_t n_out, rm_interp_error_detail *detail);
/* Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of points. */
int32_t rm_interp_fd_stencil_uniform_f32(size_t derivative_order, size_t accuracy_order, int32_t kind, float *out, size_t n_out, size_t *count, rm_interp_error_detail *detail);
/* Derivative of sampled data at every sample: out has n_x values. */
int32_t rm_interp_derivative_sampled_f32(const float *x, size_t n_x, const float *y, size_t n_y, size_t derivative_order, size_t points, float *out, size_t n_out, rm_interp_error_detail *detail);
/* Derivative of sampled data at xq (inside the data); out: 1 value. */
int32_t rm_interp_derivative_at_f32(const float *x, size_t n_x, const float *y, size_t n_y, float xq, size_t derivative_order, size_t points, float *out, rm_interp_error_detail *detail);
/* Derivative and its uncertainty at every sample: out and out_u have n_x values. */
int32_t rm_interp_derivative_sampled_u_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, size_t derivative_order, size_t points, float *out, size_t n_out, float *out_u, size_t n_out_u, rm_interp_error_detail *detail);
/* Derivative and its uncertainty at xq; out: 2 values (value, uncertainty). */
int32_t rm_interp_derivative_at_u_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, float xq, size_t derivative_order, size_t points, float *out, rm_interp_error_detail *detail);
/* Noise gain sqrt(sum w^2) of a weight table; out: 1 value. */
int32_t rm_interp_noise_gain_f32(const float *weights, size_t n_weights, float *out, rm_interp_error_detail *detail);
/* Weights of the table values for linear interpolation at xq: out has n_x values. */
int32_t rm_interp_influence_weights_linear_f32(const float *x, size_t n_x, float xq, float *out, size_t n_out, rm_interp_error_detail *detail);
/* Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x. */
int32_t rm_interp_influence_weights_cubic_f32(const float *x, size_t n_x, rm_interp_end_f32 end, float xq, float *out, size_t n_out, float *work, size_t n_work, rm_interp_error_detail *detail);
/* Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty). */
int32_t rm_interp_linear_u_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, float xq, float *out, rm_interp_error_detail *detail);
/* Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values. */
int32_t rm_interp_linear_u_cov_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *cov, size_t n_cov, float xq, float *out, rm_interp_error_detail *detail);
/* Linear interpolation with uncertainty of the table and of xq; out: 2 values. */
int32_t rm_interp_linear_u_xq_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, float xq, float u_xq, float *out, rm_interp_error_detail *detail);
/* Covariance of the linear values at xq1 and xq2; out: 1 value. */
int32_t rm_interp_covariance_between_linear_f32(const float *x, size_t n_x, const float *u_y, size_t n_u_y, float xq1, float xq2, float *out, rm_interp_error_detail *detail);
/* Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values. */
int32_t rm_interp_cubic_u_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, rm_interp_end_f32 end, float xq, float *work, size_t n_work, float *out, rm_interp_error_detail *detail);
/* Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values. */
int32_t rm_interp_cubic_u_cov_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *cov, size_t n_cov, rm_interp_end_f32 end, float xq, float *work, size_t n_work, float *out, rm_interp_error_detail *detail);
/* Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values. */
int32_t rm_interp_cubic_u_xq_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, rm_interp_end_f32 end, float xq, float u_xq, float *work, size_t n_work, float *out, rm_interp_error_detail *detail);
/* Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value. */
int32_t rm_interp_covariance_between_cubic_f32(const float *x, size_t n_x, const float *u_y, size_t n_u_y, rm_interp_end_f32 end, float xq1, float xq2, float *work, size_t n_work, float *out, rm_interp_error_detail *detail);
/* PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches. */
int32_t rm_interp_pchip_u_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, float xq, float *work, size_t n_work, float *out, int32_t *rule_switch, rm_interp_error_detail *detail);
/* PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u. */
int32_t rm_interp_pchip_u_xq_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, float xq, float u_xq, float *work, size_t n_work, float *out, int32_t *rule_switch, rm_interp_error_detail *detail);
/* Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches. */
int32_t rm_interp_akima_u_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, float xq, float *work, size_t n_work, float *out, int32_t *rule_switch, rm_interp_error_detail *detail);
/* Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u. */
int32_t rm_interp_akima_u_xq_f32(const float *x, size_t n_x, const float *y, size_t n_y, const float *u_y, size_t n_u_y, float xq, float u_xq, float *work, size_t n_work, float *out, int32_t *rule_switch, rm_interp_error_detail *detail);
/* Floater-Hormann rational interpolation (double): x/y/w: n each; no poles for any real t. extrapolate: 0 error, 1 formula past the ends. */
/* x: n; w: n (output); d: blending degree, d <= n-1. */
int32_t rm_interp_floater_hormann_weights(const double *x, size_t n, size_t d, double *w, rm_interp_error_detail *detail);
/* x/y/w: n each; out: 1. */
int32_t rm_interp_barycentric_rational_eval(const double *x, const double *y, const double *w, size_t n, double t, int32_t extrapolate, double *out, rm_interp_error_detail *detail);
/* x/y/w: n each; out: 1 (first derivative). */
int32_t rm_interp_barycentric_rational_derivative(const double *x, const double *y, const double *w, size_t n, double t, int32_t extrapolate, double *out, rm_interp_error_detail *detail);
/* x/y: n each; w: n (work, receives the weights); out: 1. */
int32_t rm_interp_floater_hormann(const double *x, const double *y, size_t n, size_t d, double *w, double t, int32_t extrapolate, double *out, rm_interp_error_detail *detail);
/* Floater-Hormann rational interpolation (float): x/y/w: n each; no poles for any real t. extrapolate: 0 error, 1 formula past the ends. */
/* x: n; w: n (output); d: blending degree, d <= n-1. */
int32_t rm_interp_floater_hormann_weights_f32(const float *x, size_t n, size_t d, float *w, rm_interp_error_detail *detail);
/* x/y/w: n each; out: 1. */
int32_t rm_interp_barycentric_rational_eval_f32(const float *x, const float *y, const float *w, size_t n, float t, int32_t extrapolate, float *out, rm_interp_error_detail *detail);
/* x/y/w: n each; out: 1 (first derivative). */
int32_t rm_interp_barycentric_rational_derivative_f32(const float *x, const float *y, const float *w, size_t n, float t, int32_t extrapolate, float *out, rm_interp_error_detail *detail);
/* x/y: n each; w: n (work, receives the weights); out: 1. */
int32_t rm_interp_floater_hormann_f32(const float *x, const float *y, size_t n, size_t d, float *w, float t, int32_t extrapolate, float *out, rm_interp_error_detail *detail);

/* Lengths for the grid and scattered functions (no status; SIZE_MAX on overflow or a bad kernel code). */
size_t rm_interp_tricubic_slopes_len(size_t nx, size_t ny, size_t nw);
size_t rm_interp_rbf_tail_len(int32_t kernel, size_t dim);
size_t rm_interp_rbf_coef_len(int32_t kernel, size_t dim, size_t n);
size_t rm_interp_rbf_work_len(int32_t kernel, size_t dim, size_t n);
/* Grids in 3 and more dimensions (T): axes holds every axis one after the other; axis_len has ndim lengths (1 to 8 axes).
 * z: row-major, last axis fastest. outside: 0 error, 1 edge, 2 extend. p: ndim values. */
int32_t rm_interp_linear_nd(const double *axes, const size_t *axis_len, size_t ndim, const double *z, size_t nz, const double *p, size_t np, int32_t outside, double *out, rm_interp_error_detail *detail);
/* As rm_interp_linear_nd; grad: ngrad = ndim partial derivatives. */
int32_t rm_interp_linear_nd_grad(const double *axes, const size_t *axis_len, size_t ndim, const double *z, size_t nz, const double *p, size_t np, int32_t outside, double *out, double *grad, size_t ngrad, rm_interp_error_detail *detail);
/* p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). z[(i*ny + j)*nw + k]. */
int32_t rm_interp_linear3(const double *x, size_t nx, const double *y, size_t ny, const double *w, size_t nw, const double *z, size_t nz, const double *p, int32_t outside, double *out, rm_interp_error_detail *detail);
/* Value of the nearest knot; out: 1. */
int32_t rm_interp_nearest_nd(const double *axes, const size_t *axis_len, size_t ndim, const double *z, size_t nz, const double *p, size_t np, int32_t outside, double *out, rm_interp_error_detail *detail);
/* slopes: nslopes >= rm_interp_tricubic_slopes_len(nx, ny, nw); work: nwork >= 3 * longest axis. */
int32_t rm_interp_tricubic_slopes(const double *x, size_t nx, const double *y, size_t ny, const double *w, size_t nw, const double *z, size_t nz, double *work, size_t nwork, double *slopes, size_t nslopes, rm_interp_error_detail *detail);
/* p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). */
int32_t rm_interp_tricubic(const double *x, size_t nx, const double *y, size_t ny, const double *w, size_t nw, const double *z, size_t nz, const double *slopes, size_t nslopes, const double *p, int32_t outside, double *out, rm_interp_error_detail *detail);
/* Scattered points (T): kernel 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric; dim 1 to 3; pts: n*dim, point by point.
 * work: nwork >= rm_interp_rbf_work_len; coef: ncoef >= rm_interp_rbf_coef_len; cond: 1 (condition estimate). */
int32_t rm_interp_rbf_fit(int32_t kernel, size_t dim, const double *pts, const double *y, size_t n, double shape, double smoothing, double *work, size_t nwork, double *coef, size_t ncoef, double *cond, rm_interp_error_detail *detail);
/* coef from rm_interp_rbf_fit; p: dim values; out: 1. */
int32_t rm_interp_rbf_value(int32_t kernel, size_t dim, const double *pts, size_t n, const double *coef, size_t ncoef, double shape, const double *p, double *out, rm_interp_error_detail *detail);
/* Inverse-distance weighting; power: 1 or more; out: 1. */
int32_t rm_interp_idw_value(size_t dim, const double *pts, const double *y, size_t n, uint32_t power, const double *p, double *out, rm_interp_error_detail *detail);
/* Grids in 3 and more dimensions (float): axes holds every axis one after the other; axis_len has ndim lengths (1 to 8 axes).
 * z: row-major, last axis fastest. outside: 0 error, 1 edge, 2 extend. p: ndim values. */
int32_t rm_interp_linear_nd_f32(const float *axes, const size_t *axis_len, size_t ndim, const float *z, size_t nz, const float *p, size_t np, int32_t outside, float *out, rm_interp_error_detail *detail);
/* As rm_interp_linear_nd; grad: ngrad = ndim partial derivatives. */
int32_t rm_interp_linear_nd_grad_f32(const float *axes, const size_t *axis_len, size_t ndim, const float *z, size_t nz, const float *p, size_t np, int32_t outside, float *out, float *grad, size_t ngrad, rm_interp_error_detail *detail);
/* p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). z[(i*ny + j)*nw + k]. */
int32_t rm_interp_linear3_f32(const float *x, size_t nx, const float *y, size_t ny, const float *w, size_t nw, const float *z, size_t nz, const float *p, int32_t outside, float *out, rm_interp_error_detail *detail);
/* Value of the nearest knot; out: 1. */
int32_t rm_interp_nearest_nd_f32(const float *axes, const size_t *axis_len, size_t ndim, const float *z, size_t nz, const float *p, size_t np, int32_t outside, float *out, rm_interp_error_detail *detail);
/* slopes: nslopes >= rm_interp_tricubic_slopes_len(nx, ny, nw); work: nwork >= 3 * longest axis. */
int32_t rm_interp_tricubic_slopes_f32(const float *x, size_t nx, const float *y, size_t ny, const float *w, size_t nw, const float *z, size_t nz, float *work, size_t nwork, float *slopes, size_t nslopes, rm_interp_error_detail *detail);
/* p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). */
int32_t rm_interp_tricubic_f32(const float *x, size_t nx, const float *y, size_t ny, const float *w, size_t nw, const float *z, size_t nz, const float *slopes, size_t nslopes, const float *p, int32_t outside, float *out, rm_interp_error_detail *detail);
/* Scattered points (float): kernel 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric; dim 1 to 3; pts: n*dim, point by point.
 * work: nwork >= rm_interp_rbf_work_len; coef: ncoef >= rm_interp_rbf_coef_len; cond: 1 (condition estimate). */
int32_t rm_interp_rbf_fit_f32(int32_t kernel, size_t dim, const float *pts, const float *y, size_t n, float shape, float smoothing, float *work, size_t nwork, float *coef, size_t ncoef, float *cond, rm_interp_error_detail *detail);
/* coef from rm_interp_rbf_fit; p: dim values; out: 1. */
int32_t rm_interp_rbf_value_f32(int32_t kernel, size_t dim, const float *pts, size_t n, const float *coef, size_t ncoef, float shape, const float *p, float *out, rm_interp_error_detail *detail);
/* Inverse-distance weighting; power: 1 or more; out: 1. */
int32_t rm_interp_idw_value_f32(size_t dim, const float *pts, const float *y, size_t n, uint32_t power, const float *p, float *out, rm_interp_error_detail *detail);



/* BEGIN GENERATED NUMBER FORMS */
/* @generated by tools/gen_c_number_forms.py. Do not edit this block. */
typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;
int32_t rm_interp_check_grid_ratio(const rm_ratio *x, size_t n, size_t min_points, rm_interp_error_detail *detail);
int32_t rm_interp_check_grid_i64(const int64_t *x, size_t n, size_t min_points, rm_interp_error_detail *detail);
int32_t rm_interp_check_values_ratio(const rm_ratio *v, size_t n, rm_interp_error_detail *detail);
int32_t rm_interp_check_values_i64(const int64_t *v, size_t n, rm_interp_error_detail *detail);
int32_t rm_interp_find_interval_ratio(const rm_ratio *x, size_t n, rm_ratio t, size_t *out, rm_interp_error_detail *detail);
int32_t rm_interp_find_interval_i64(const int64_t *x, size_t n, int64_t t, size_t *out, rm_interp_error_detail *detail);
/* END GENERATED NUMBER FORMS */

#ifdef __cplusplus
}
#endif
#endif
