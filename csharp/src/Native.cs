// Native declarations of capi/include/ricemath_interp.h (one declaration per C function).
using System.Runtime.InteropServices;

namespace RiceMath.Interp;

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_interp_capi";

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_spline_slopes(double* x, double* y, nuint n, NativeEnd endv, double* work, double* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_periodic_spline_slopes(double* x, double* y, nuint n, double* work, double* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_pchip_slopes(double* x, double* y, nuint n, double* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_akima_slopes(double* x, double* y, nuint n, double* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_makima_slopes(double* x, double* y, nuint n, double* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_spline_slopes_f32(float* x, float* y, nuint n, NativeEndF32 endv, float* work, float* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_periodic_spline_slopes_f32(float* x, float* y, nuint n, float* work, float* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_pchip_slopes_f32(float* x, float* y, nuint n, float* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_akima_slopes_f32(float* x, float* y, nuint n, float* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_makima_slopes_f32(float* x, float* y, nuint n, float* d, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_check_grid(double* x, nuint n, nuint min_points, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_check_values(double* v, nuint n, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_find_interval(double* x, nuint n, double t, nuint* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_eval(NativeCurve* curve, double t, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_integral(NativeCurve* curve, double a, double b, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_eval(NativeCurve* curve, double t, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_integral(NativeCurve* curve, double a, double b, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_check_grid_f32(float* x, nuint n, nuint min_points, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_check_values_f32(float* v, nuint n, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_find_interval_f32(float* x, nuint n, float t, nuint* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_eval_f32(NativeCurveF32* curve, float t, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_integral_f32(NativeCurveF32* curve, float a, float b, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_eval_f32(NativeCurveF32* curve, float t, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_integral_f32(NativeCurveF32* curve, float a, float b, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_error_kind(int code);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nint rm_interp_error_kind_name(int code);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nint rm_interp_status_name(int status);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nint rm_interp_version();

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_values_sorted(NativeCurve* curve, double* t, nuint m, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_values_sorted(NativeCurve* curve, double* t, nuint m, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bilinear(NativeGrid* grid, double px, double py, int extrapolate, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bicubic_slopes(NativeGrid* grid, double* work, double* slopes, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bicubic(NativeGrid* grid, double* slopes, double px, double py, int extrapolate, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_values_sorted_f32(NativeCurveF32* curve, float* t, nuint m, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_values_sorted_f32(NativeCurveF32* curve, float* t, nuint m, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bilinear_f32(NativeGridF32* grid, float px, float py, int extrapolate, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bicubic_slopes_f32(NativeGridF32* grid, float* work, float* slopes, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bicubic_f32(NativeGridF32* grid, float* slopes, float px, float py, int extrapolate, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_basis(double* t, nuint nt, nuint k, double x, double* outv, nuint nout, nuint* span, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_basis_derivs(double* t, nuint nt, nuint k, double x, nuint order, double* outv, nuint nout, nuint* span, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_value(double* t, nuint nt, double* c, nuint nc, nuint k, double x, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_derivative(double* t, nuint nt, double* c, nuint nc, nuint k, double x, nuint order, int extrapolate, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_integral(double* t, nuint nt, double* c, nuint nc, nuint k, double a, double b, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_insert_knot(double* t, nuint nt, double* c, nuint nc, nuint k, double x, double* tOut, nuint ntOut, double* cOut, nuint ncOut, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_interpolate_knots(double* t, nuint nt, double* x, double* y, nuint n, nuint k, double* c, nuint nc, double* work, nuint nwork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_interpolate(double* x, double* y, nuint n, nuint k, double* t, nuint nt, double* c, nuint nc, double* work, nuint nwork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_interpolate_end(double* x, double* y, nuint n, nuint k, int end, double* left, double* right, nuint nend, double* t, nuint nt, double* c, nuint nc, double* work, nuint nwork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_least_squares(double* t, nuint nt, double* x, double* y, nuint n, nuint k, double* c, nuint nc, double* work, nuint nwork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_smoothing_spline_lambda(double* x, double* y, double* w, nuint n, double param, double* fit, double* slopes, double* work, nuint nwork, double* info, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_smoothing_spline_sse(double* x, double* y, double* w, nuint n, double param, double* fit, double* slopes, double* work, nuint nwork, double* info, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_smoothing_spline_gcv(double* x, double* y, double* w, nuint n, double param, double* fit, double* slopes, double* work, nuint nwork, double* info, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_basis_f32(float* t, nuint nt, nuint k, float x, float* outv, nuint nout, nuint* span, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_basis_derivs_f32(float* t, nuint nt, nuint k, float x, nuint order, float* outv, nuint nout, nuint* span, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_value_f32(float* t, nuint nt, float* c, nuint nc, nuint k, float x, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_derivative_f32(float* t, nuint nt, float* c, nuint nc, nuint k, float x, nuint order, int extrapolate, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_integral_f32(float* t, nuint nt, float* c, nuint nc, nuint k, float a, float b, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_insert_knot_f32(float* t, nuint nt, float* c, nuint nc, nuint k, float x, float* tOut, nuint ntOut, float* cOut, nuint ncOut, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_interpolate_knots_f32(float* t, nuint nt, float* x, float* y, nuint n, nuint k, float* c, nuint nc, float* work, nuint nwork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_interpolate_f32(float* x, float* y, nuint n, nuint k, float* t, nuint nt, float* c, nuint nc, float* work, nuint nwork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_interpolate_end_f32(float* x, float* y, nuint n, nuint k, int end, float* left, float* right, nuint nend, float* t, nuint nt, float* c, nuint nc, float* work, nuint nwork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_bspline_least_squares_f32(float* t, nuint nt, float* x, float* y, nuint n, nuint k, float* c, nuint nc, float* work, nuint nwork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_smoothing_spline_lambda_f32(float* x, float* y, float* w, nuint n, float param, float* fit, float* slopes, float* work, nuint nwork, float* info, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_smoothing_spline_sse_f32(float* x, float* y, float* w, nuint n, float param, float* fit, float* slopes, float* work, nuint nwork, float* info, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_smoothing_spline_gcv_f32(float* x, float* y, float* w, nuint n, float param, float* fit, float* slopes, float* work, nuint nwork, float* info, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_floater_hormann_weights(double* x, nuint n, nuint d, double* w, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_barycentric_rational_eval(double* x, double* y, double* w, nuint n, double t, int extrapolate, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_barycentric_rational_derivative(double* x, double* y, double* w, nuint n, double t, int extrapolate, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_floater_hormann(double* x, double* y, nuint n, nuint d, double* w, double t, int extrapolate, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_floater_hormann_weights_f32(float* x, nuint n, nuint d, float* w, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_barycentric_rational_eval_f32(float* x, float* y, float* w, nuint n, float t, int extrapolate, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_barycentric_rational_derivative_f32(float* x, float* y, float* w, nuint n, float t, int extrapolate, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_floater_hormann_f32(float* x, float* y, nuint n, nuint d, float* w, float t, int extrapolate, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_nd(double* axes, nuint* axis_len, nuint ndim, double* z, nuint nz, double* p, nuint np, int outside, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_nd_grad(double* axes, nuint* axis_len, nuint ndim, double* z, nuint nz, double* p, nuint np, int outside, double* outv, double* grad, nuint ngrad, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear3(double* x, nuint nx, double* y, nuint ny, double* w, nuint nw, double* z, nuint nz, double* p, int outside, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_nearest_nd(double* axes, nuint* axis_len, nuint ndim, double* z, nuint nz, double* p, nuint np, int outside, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_tricubic_slopes(double* x, nuint nx, double* y, nuint ny, double* w, nuint nw, double* z, nuint nz, double* work, nuint nwork, double* slopes, nuint nslopes, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_tricubic(double* x, nuint nx, double* y, nuint ny, double* w, nuint nw, double* z, nuint nz, double* slopes, nuint nslopes, double* p, int outside, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_rbf_fit(int kernel, nuint dim, double* pts, double* y, nuint n, double shape, double smoothing, double* work, nuint nwork, double* coef, nuint ncoef, double* cond, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_rbf_value(int kernel, nuint dim, double* pts, nuint n, double* coef, nuint ncoef, double shape, double* p, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_idw_value(nuint dim, double* pts, double* y, nuint n, uint power, double* p, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_nd_f32(float* axes, nuint* axis_len, nuint ndim, float* z, nuint nz, float* p, nuint np, int outside, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_nd_grad_f32(float* axes, nuint* axis_len, nuint ndim, float* z, nuint nz, float* p, nuint np, int outside, float* outv, float* grad, nuint ngrad, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear3_f32(float* x, nuint nx, float* y, nuint ny, float* w, nuint nw, float* z, nuint nz, float* p, int outside, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_nearest_nd_f32(float* axes, nuint* axis_len, nuint ndim, float* z, nuint nz, float* p, nuint np, int outside, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_tricubic_slopes_f32(float* x, nuint nx, float* y, nuint ny, float* w, nuint nw, float* z, nuint nz, float* work, nuint nwork, float* slopes, nuint nslopes, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_tricubic_f32(float* x, nuint nx, float* y, nuint ny, float* w, nuint nw, float* z, nuint nz, float* slopes, nuint nslopes, float* p, int outside, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_rbf_fit_f32(int kernel, nuint dim, float* pts, float* y, nuint n, float shape, float smoothing, float* work, nuint nwork, float* coef, nuint ncoef, float* cond, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_rbf_value_f32(int kernel, nuint dim, float* pts, nuint n, float* coef, nuint ncoef, float shape, float* p, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_idw_value_f32(nuint dim, float* pts, float* y, nuint n, uint power, float* p, float* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint rm_interp_tricubic_slopes_len(nuint nx, nuint ny, nuint nw);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint rm_interp_rbf_coef_len(int kernel, nuint dim, nuint n);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint rm_interp_rbf_work_len(int kernel, nuint dim, nuint n);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint rm_interp_aaa_work_len(nuint n, nuint max_degree);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_aaa_fit(double* z, double* f, nuint n, double tolerance, nuint max_degree, double* outv, nuint nout, double* work, nuint nwork, nuint* m, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_aaa_eval(double* fit, nuint nfit, double x, double* outv, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_aaa_fit_f32(float* z, float* f, nuint n, float tolerance, nuint max_degree, float* outv, nuint nout, float* work, nuint nwork, nuint* m, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_aaa_eval_f32(float* fit, nuint nfit, float x, float* outv, ErrorDetail* detail);
}
