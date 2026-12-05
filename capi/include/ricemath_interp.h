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

#ifdef __cplusplus
}
#endif
#endif
