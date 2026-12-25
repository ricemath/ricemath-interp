// Finite-difference weights, derivatives of sampled data and values with uncertainty (float).
namespace RiceMath.Interp;

public static unsafe partial class Interp
{
    private static NativeEndF32 NE32(End e) => new() { Kind = (int)e.Kind, Left = (float)e.Left, Right = (float)e.Right };

    private static float[] W32(int n) => new float[Math.Max(n, 1)];

    /// <summary>Weights of the derivative of the given order at x0 for the nodes.</summary>
    public static float[] FdWeights(float x0, ReadOnlySpan<float> nodes, int derivativeOrder)
    {
        float[] o = W32(nodes.Length), w = W32(nodes.Length * nodes.Length * 2 + 8);
        ErrorDetail det;
        int s;
        fixed (float* pn = P(nodes), po = o, pw = w)
        {
            s = Native.rm_interp_fd_weights_f32(x0, pn, (nuint)nodes.Length, (nuint)derivativeOrder, po, (nuint)nodes.Length, pw, (nuint)w.Length, &det);
        }

        Fail(s, det);
        return nodes.Length == 0 ? [] : o;
    }

    /// <summary>Weights of all orders 0..maxOrder: row m (length nodes.Length) holds the weights of order m.</summary>
    public static float[] FdWeightsAllOrders(float x0, ReadOnlySpan<float> nodes, int maxOrder)
    {
        int n = nodes.Length * (maxOrder + 1);
        float[] o = W32(n);
        ErrorDetail det;
        int s;
        fixed (float* pn = P(nodes), po = o)
        {
            s = Native.rm_interp_fd_weights_all_orders_f32(x0, pn, (nuint)nodes.Length, (nuint)maxOrder, po, (nuint)n, &det);
        }

        Fail(s, det);
        return o[..n];
    }

    /// <summary>Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward), written to output (up to 64 values); returns the number of points.</summary>
    public static int FdStencilUniform(int derivativeOrder, int accuracyOrder, int kind, Span<float> output)
    {
        float[] o = W32(64);
        ErrorDetail det;
        nuint count;
        int s;
        fixed (float* po = o)
        {
            s = Native.rm_interp_fd_stencil_uniform_f32((nuint)derivativeOrder, (nuint)accuracyOrder, kind, po, (nuint)o.Length, &count, &det);
        }

        Fail(s, det);
        o.AsSpan(0, (int)count).CopyTo(output);
        return (int)count;
    }

    /// <summary>Derivative of sampled data at every sample.</summary>
    public static float[] DerivativeSampled(ReadOnlySpan<float> x, ReadOnlySpan<float> y, int derivativeOrder, int points)
    {
        float[] o = W32(x.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), po = o)
        {
            s = Native.rm_interp_derivative_sampled_f32(px, (nuint)x.Length, py, (nuint)y.Length, (nuint)derivativeOrder, (nuint)points, po, (nuint)x.Length, &det);
        }

        Fail(s, det);
        return o[..x.Length];
    }

    /// <summary>Derivative of sampled data at xq, inside the data.</summary>
    public static float DerivativeAt(ReadOnlySpan<float> x, ReadOnlySpan<float> y, float xq, int derivativeOrder, int points)
    {
        float o = 0;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y))
        {
            s = Native.rm_interp_derivative_at_f32(px, (nuint)x.Length, py, (nuint)y.Length, xq, (nuint)derivativeOrder, (nuint)points, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Derivative and its uncertainty at every sample.</summary>
    public static (float[] Value, float[] Uncertainty) DerivativeSampledU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, int derivativeOrder, int points)
    {
        float[] o = W32(x.Length), u = W32(x.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY), po = o, pq = u)
        {
            s = Native.rm_interp_derivative_sampled_u_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, (nuint)derivativeOrder, (nuint)points, po, (nuint)x.Length, pq, (nuint)x.Length, &det);
        }

        Fail(s, det);
        return (o[..x.Length], u[..x.Length]);
    }

    /// <summary>Derivative and its uncertainty at xq.</summary>
    public static (float Value, float Uncertainty) DerivativeAtU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, float xq, int derivativeOrder, int points)
    {
        float* o = stackalloc float[2];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY))
        {
            s = Native.rm_interp_derivative_at_u_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, (nuint)derivativeOrder, (nuint)points, o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Noise gain sqrt(sum w^2) of a weight table.</summary>
    public static float NoiseGain(ReadOnlySpan<float> weights)
    {
        float o = 0;
        ErrorDetail det;
        int s;
        fixed (float* pw = P(weights))
        {
            s = Native.rm_interp_noise_gain_f32(pw, (nuint)weights.Length, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Weights of the table values for linear interpolation at xq.</summary>
    public static float[] InfluenceWeightsLinear(ReadOnlySpan<float> x, float xq)
    {
        float[] o = W32(x.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), po = o)
        {
            s = Native.rm_interp_influence_weights_linear_f32(px, (nuint)x.Length, xq, po, (nuint)x.Length, &det);
        }

        Fail(s, det);
        return o[..x.Length];
    }

    /// <summary>Weights of the table values for the cubic spline at xq.</summary>
    public static float[] InfluenceWeightsCubic(ReadOnlySpan<float> x, End end, float xq)
    {
        float[] o = W32(x.Length), w = W32(3 * x.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), po = o, pw = w)
        {
            s = Native.rm_interp_influence_weights_cubic_f32(px, (nuint)x.Length, NE32(end), xq, po, (nuint)x.Length, pw, (nuint)(3 * x.Length), &det);
        }

        Fail(s, det);
        return o[..x.Length];
    }

    /// <summary>Linear interpolation with uncertainty from independent uncertainties of y.</summary>
    public static (float Value, float Uncertainty) LinearU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, float xq)
    {
        float* o = stackalloc float[2];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY))
        {
            s = Native.rm_interp_linear_u_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Linear interpolation with uncertainty from a covariance matrix (n*n, row-major).</summary>
    public static (float Value, float Uncertainty) LinearUCov(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> cov, float xq)
    {
        float* o = stackalloc float[2];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pc = P(cov))
        {
            s = Native.rm_interp_linear_u_cov_f32(px, (nuint)x.Length, py, (nuint)y.Length, pc, (nuint)cov.Length, xq, o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Linear interpolation with uncertainty of the table and of xq.</summary>
    public static (float Value, float Uncertainty) LinearUXq(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, float xq, float uXq)
    {
        float* o = stackalloc float[2];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY))
        {
            s = Native.rm_interp_linear_u_xq_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, uXq, o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Covariance of the linear values at xq1 and xq2.</summary>
    public static float CovarianceBetweenLinear(ReadOnlySpan<float> x, ReadOnlySpan<float> uY, float xq1, float xq2)
    {
        float o = 0;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), pu = P(uY))
        {
            s = Native.rm_interp_covariance_between_linear_f32(px, (nuint)x.Length, pu, (nuint)uY.Length, xq1, xq2, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Cubic spline value with uncertainty.</summary>
    public static (float Value, float Uncertainty) CubicU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, End end, float xq)
    {
        float* o = stackalloc float[2];
        float[] w = W32(4 * x.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_cubic_u_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, NE32(end), xq, pw, (nuint)(4 * x.Length), o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Cubic spline value with uncertainty from a covariance matrix (n*n, row-major).</summary>
    public static (float Value, float Uncertainty) CubicUCov(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> cov, End end, float xq)
    {
        float* o = stackalloc float[2];
        float[] w = W32(4 * x.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pc = P(cov), pw = w)
        {
            s = Native.rm_interp_cubic_u_cov_f32(px, (nuint)x.Length, py, (nuint)y.Length, pc, (nuint)cov.Length, NE32(end), xq, pw, (nuint)(4 * x.Length), o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Cubic spline value with uncertainty of the table and of xq.</summary>
    public static (float Value, float Uncertainty) CubicUXq(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, End end, float xq, float uXq)
    {
        float* o = stackalloc float[2];
        float[] w = W32(4 * x.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_cubic_u_xq_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, NE32(end), xq, uXq, pw, (nuint)(4 * x.Length), o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Covariance of the cubic spline values at xq1 and xq2.</summary>
    public static float CovarianceBetweenCubic(ReadOnlySpan<float> x, ReadOnlySpan<float> uY, End end, float xq1, float xq2)
    {
        float o = 0;
        float[] w = W32(5 * x.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_covariance_between_cubic_f32(px, (nuint)x.Length, pu, (nuint)uY.Length, NE32(end), xq1, xq2, pw, (nuint)(5 * x.Length), &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>PCHIP value with uncertainty; RuleSwitch is true when the slope rule switches.</summary>
    public static (float Value, float Uncertainty, bool RuleSwitch) PchipU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, float xq)
    {
        float* o = stackalloc float[2];
        float[] w = W32(3 * x.Length);
        int flag = 0;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_pchip_u_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, pw, (nuint)(3 * x.Length), o, &flag, &det);
        }

        Fail(s, det);
        return (o[0], o[1], flag != 0);
    }

    /// <summary>PCHIP value with uncertainty of the table and of xq.</summary>
    public static (float Value, float Uncertainty, bool RuleSwitch) PchipUXq(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, float xq, float uXq)
    {
        float* o = stackalloc float[2];
        float[] w = W32(3 * x.Length);
        int flag = 0;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_pchip_u_xq_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, uXq, pw, (nuint)(3 * x.Length), o, &flag, &det);
        }

        Fail(s, det);
        return (o[0], o[1], flag != 0);
    }

    /// <summary>Akima value with uncertainty; RuleSwitch is true when the slope rule switches.</summary>
    public static (float Value, float Uncertainty, bool RuleSwitch) AkimaU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, float xq)
    {
        float* o = stackalloc float[2];
        float[] w = W32(3 * x.Length);
        int flag = 0;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_akima_u_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, pw, (nuint)(3 * x.Length), o, &flag, &det);
        }

        Fail(s, det);
        return (o[0], o[1], flag != 0);
    }

    /// <summary>Akima value with uncertainty of the table and of xq.</summary>
    public static (float Value, float Uncertainty, bool RuleSwitch) AkimaUXq(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, float xq, float uXq)
    {
        float* o = stackalloc float[2];
        float[] w = W32(3 * x.Length);
        int flag = 0;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_akima_u_xq_f32(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, uXq, pw, (nuint)(3 * x.Length), o, &flag, &det);
        }

        Fail(s, det);
        return (o[0], o[1], flag != 0);
    }
}
