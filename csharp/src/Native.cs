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

}
