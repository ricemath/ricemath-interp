// Native declarations of the derivative and uncertainty functions of capi/include/ricemath_interp.h.
using System.Runtime.InteropServices;

namespace RiceMath.Interp;

internal static unsafe partial class Native
{
    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_fd_weights(double x0, double* nodes, nuint nNodes, nuint order, double* o, nuint nOut, double* work, nuint nWork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_fd_weights_all_orders(double x0, double* nodes, nuint nNodes, nuint maxOrder, double* o, nuint nOut, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_fd_stencil_uniform(nuint order, nuint accuracy, int kind, double* o, nuint nOut, nuint* count, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_derivative_sampled(double* x, nuint nx, double* y, nuint ny, nuint order, nuint points, double* o, nuint nOut, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_derivative_at(double* x, nuint nx, double* y, nuint ny, double xq, nuint order, nuint points, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_derivative_sampled_u(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, nuint order, nuint points, double* o, nuint nOut, double* ou, nuint nOutU, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_derivative_at_u(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, double xq, nuint order, nuint points, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_noise_gain(double* weights, nuint n, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_influence_weights_linear(double* x, nuint nx, double xq, double* o, nuint nOut, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_influence_weights_cubic(double* x, nuint nx, NativeEnd endv, double xq, double* o, nuint nOut, double* work, nuint nWork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_u(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, double xq, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_u_cov(double* x, nuint nx, double* y, nuint ny, double* cov, nuint nCov, double xq, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_u_xq(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, double xq, double uxq, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_covariance_between_linear(double* x, nuint nx, double* uy, nuint nuy, double xq1, double xq2, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_u(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, NativeEnd endv, double xq, double* work, nuint nWork, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_u_cov(double* x, nuint nx, double* y, nuint ny, double* cov, nuint nCov, NativeEnd endv, double xq, double* work, nuint nWork, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_u_xq(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, NativeEnd endv, double xq, double uxq, double* work, nuint nWork, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_covariance_between_cubic(double* x, nuint nx, double* uy, nuint nuy, NativeEnd endv, double xq1, double xq2, double* work, nuint nWork, double* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_pchip_u(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, double xq, double* work, nuint nWork, double* o, int* ruleSwitch, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_pchip_u_xq(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, double xq, double uxq, double* work, nuint nWork, double* o, int* ruleSwitch, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_akima_u(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, double xq, double* work, nuint nWork, double* o, int* ruleSwitch, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_akima_u_xq(double* x, nuint nx, double* y, nuint ny, double* uy, nuint nuy, double xq, double uxq, double* work, nuint nWork, double* o, int* ruleSwitch, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_fd_weights_f32(float x0, float* nodes, nuint nNodes, nuint order, float* o, nuint nOut, float* work, nuint nWork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_fd_weights_all_orders_f32(float x0, float* nodes, nuint nNodes, nuint maxOrder, float* o, nuint nOut, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_fd_stencil_uniform_f32(nuint order, nuint accuracy, int kind, float* o, nuint nOut, nuint* count, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_derivative_sampled_f32(float* x, nuint nx, float* y, nuint ny, nuint order, nuint points, float* o, nuint nOut, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_derivative_at_f32(float* x, nuint nx, float* y, nuint ny, float xq, nuint order, nuint points, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_derivative_sampled_u_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, nuint order, nuint points, float* o, nuint nOut, float* ou, nuint nOutU, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_derivative_at_u_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, float xq, nuint order, nuint points, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_noise_gain_f32(float* weights, nuint n, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_influence_weights_linear_f32(float* x, nuint nx, float xq, float* o, nuint nOut, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_influence_weights_cubic_f32(float* x, nuint nx, NativeEndF32 endv, float xq, float* o, nuint nOut, float* work, nuint nWork, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_u_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, float xq, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_u_cov_f32(float* x, nuint nx, float* y, nuint ny, float* cov, nuint nCov, float xq, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_linear_u_xq_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, float xq, float uxq, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_covariance_between_linear_f32(float* x, nuint nx, float* uy, nuint nuy, float xq1, float xq2, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_u_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, NativeEndF32 endv, float xq, float* work, nuint nWork, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_u_cov_f32(float* x, nuint nx, float* y, nuint ny, float* cov, nuint nCov, NativeEndF32 endv, float xq, float* work, nuint nWork, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_cubic_u_xq_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, NativeEndF32 endv, float xq, float uxq, float* work, nuint nWork, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_covariance_between_cubic_f32(float* x, nuint nx, float* uy, nuint nuy, NativeEndF32 endv, float xq1, float xq2, float* work, nuint nWork, float* o, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_pchip_u_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, float xq, float* work, nuint nWork, float* o, int* ruleSwitch, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_pchip_u_xq_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, float xq, float uxq, float* work, nuint nWork, float* o, int* ruleSwitch, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_akima_u_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, float xq, float* work, nuint nWork, float* o, int* ruleSwitch, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_interp_akima_u_xq_f32(float* x, nuint nx, float* y, nuint ny, float* uy, nuint nuy, float xq, float uxq, float* work, nuint nWork, float* o, int* ruleSwitch, ErrorDetail* detail);
}
