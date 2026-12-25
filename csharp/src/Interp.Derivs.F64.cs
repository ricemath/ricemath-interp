// Finite-difference weights, derivatives of sampled data and values with uncertainty (double).
namespace RiceMath.Interp;

public static unsafe partial class Interp
{
    private static NativeEnd NE(End e) => new() { Kind = (int)e.Kind, Left = e.Left, Right = e.Right };

    private static double[] W(int n) => new double[Math.Max(n, 1)];

    /// <summary>Weights of the derivative of the given order at x0 for the nodes.</summary>
    public static double[] FdWeights(double x0, ReadOnlySpan<double> nodes, int derivativeOrder)
    {
        double[] o = W(nodes.Length), w = W(nodes.Length * nodes.Length * 2 + 8);
        ErrorDetail det;
        int s;
        fixed (double* pn = P(nodes), po = o, pw = w)
        {
            s = Native.rm_interp_fd_weights(x0, pn, (nuint)nodes.Length, (nuint)derivativeOrder, po, (nuint)nodes.Length, pw, (nuint)w.Length, &det);
        }

        Fail(s, det);
        return nodes.Length == 0 ? [] : o;
    }

    /// <summary>Weights of all orders 0..maxOrder: row m (length nodes.Length) holds the weights of order m.</summary>
    public static double[] FdWeightsAllOrders(double x0, ReadOnlySpan<double> nodes, int maxOrder)
    {
        int n = nodes.Length * (maxOrder + 1);
        double[] o = W(n);
        ErrorDetail det;
        int s;
        fixed (double* pn = P(nodes), po = o)
        {
            s = Native.rm_interp_fd_weights_all_orders(x0, pn, (nuint)nodes.Length, (nuint)maxOrder, po, (nuint)n, &det);
        }

        Fail(s, det);
        return o[..n];
    }

    /// <summary>Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward).</summary>
    public static double[] FdStencilUniform(int derivativeOrder, int accuracyOrder, int kind)
    {
        double[] o = W(64);
        ErrorDetail det;
        nuint count;
        int s;
        fixed (double* po = o)
        {
            s = Native.rm_interp_fd_stencil_uniform((nuint)derivativeOrder, (nuint)accuracyOrder, kind, po, (nuint)o.Length, &count, &det);
        }

        Fail(s, det);
        return o[..(int)count];
    }

    /// <summary>Derivative of sampled data at every sample.</summary>
    public static double[] DerivativeSampled(ReadOnlySpan<double> x, ReadOnlySpan<double> y, int derivativeOrder, int points)
    {
        double[] o = W(x.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), po = o)
        {
            s = Native.rm_interp_derivative_sampled(px, (nuint)x.Length, py, (nuint)y.Length, (nuint)derivativeOrder, (nuint)points, po, (nuint)x.Length, &det);
        }

        Fail(s, det);
        return o[..x.Length];
    }

    /// <summary>Derivative of sampled data at xq, inside the data.</summary>
    public static double DerivativeAt(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double xq, int derivativeOrder, int points)
    {
        double o = 0;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y))
        {
            s = Native.rm_interp_derivative_at(px, (nuint)x.Length, py, (nuint)y.Length, xq, (nuint)derivativeOrder, (nuint)points, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Derivative and its uncertainty at every sample.</summary>
    public static (double[] Value, double[] Uncertainty) DerivativeSampledU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, int derivativeOrder, int points)
    {
        double[] o = W(x.Length), u = W(x.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY), po = o, pq = u)
        {
            s = Native.rm_interp_derivative_sampled_u(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, (nuint)derivativeOrder, (nuint)points, po, (nuint)x.Length, pq, (nuint)x.Length, &det);
        }

        Fail(s, det);
        return (o[..x.Length], u[..x.Length]);
    }

    /// <summary>Derivative and its uncertainty at xq.</summary>
    public static (double Value, double Uncertainty) DerivativeAtU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, double xq, int derivativeOrder, int points)
    {
        double* o = stackalloc double[2];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY))
        {
            s = Native.rm_interp_derivative_at_u(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, (nuint)derivativeOrder, (nuint)points, o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Noise gain sqrt(sum w^2) of a weight table.</summary>
    public static double NoiseGain(ReadOnlySpan<double> weights)
    {
        double o = 0;
        ErrorDetail det;
        int s;
        fixed (double* pw = P(weights))
        {
            s = Native.rm_interp_noise_gain(pw, (nuint)weights.Length, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Weights of the table values for linear interpolation at xq.</summary>
    public static double[] InfluenceWeightsLinear(ReadOnlySpan<double> x, double xq)
    {
        double[] o = W(x.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), po = o)
        {
            s = Native.rm_interp_influence_weights_linear(px, (nuint)x.Length, xq, po, (nuint)x.Length, &det);
        }

        Fail(s, det);
        return o[..x.Length];
    }

    /// <summary>Weights of the table values for the cubic spline at xq.</summary>
    public static double[] InfluenceWeightsCubic(ReadOnlySpan<double> x, End end, double xq)
    {
        double[] o = W(x.Length), w = W(3 * x.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), po = o, pw = w)
        {
            s = Native.rm_interp_influence_weights_cubic(px, (nuint)x.Length, NE(end), xq, po, (nuint)x.Length, pw, (nuint)(3 * x.Length), &det);
        }

        Fail(s, det);
        return o[..x.Length];
    }

    /// <summary>Linear interpolation with uncertainty from independent uncertainties of y.</summary>
    public static (double Value, double Uncertainty) LinearU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, double xq)
    {
        double* o = stackalloc double[2];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY))
        {
            s = Native.rm_interp_linear_u(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Linear interpolation with uncertainty from a covariance matrix (n*n, row-major).</summary>
    public static (double Value, double Uncertainty) LinearUCov(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> cov, double xq)
    {
        double* o = stackalloc double[2];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pc = P(cov))
        {
            s = Native.rm_interp_linear_u_cov(px, (nuint)x.Length, py, (nuint)y.Length, pc, (nuint)cov.Length, xq, o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Linear interpolation with uncertainty of the table and of xq.</summary>
    public static (double Value, double Uncertainty) LinearUXq(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, double xq, double uXq)
    {
        double* o = stackalloc double[2];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY))
        {
            s = Native.rm_interp_linear_u_xq(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, uXq, o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Covariance of the linear values at xq1 and xq2.</summary>
    public static double CovarianceBetweenLinear(ReadOnlySpan<double> x, ReadOnlySpan<double> uY, double xq1, double xq2)
    {
        double o = 0;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), pu = P(uY))
        {
            s = Native.rm_interp_covariance_between_linear(px, (nuint)x.Length, pu, (nuint)uY.Length, xq1, xq2, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Cubic spline value with uncertainty.</summary>
    public static (double Value, double Uncertainty) CubicU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, End end, double xq)
    {
        double* o = stackalloc double[2];
        double[] w = W(4 * x.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_cubic_u(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, NE(end), xq, pw, (nuint)(4 * x.Length), o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Cubic spline value with uncertainty from a covariance matrix (n*n, row-major).</summary>
    public static (double Value, double Uncertainty) CubicUCov(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> cov, End end, double xq)
    {
        double* o = stackalloc double[2];
        double[] w = W(4 * x.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pc = P(cov), pw = w)
        {
            s = Native.rm_interp_cubic_u_cov(px, (nuint)x.Length, py, (nuint)y.Length, pc, (nuint)cov.Length, NE(end), xq, pw, (nuint)(4 * x.Length), o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Cubic spline value with uncertainty of the table and of xq.</summary>
    public static (double Value, double Uncertainty) CubicUXq(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, End end, double xq, double uXq)
    {
        double* o = stackalloc double[2];
        double[] w = W(4 * x.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_cubic_u_xq(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, NE(end), xq, uXq, pw, (nuint)(4 * x.Length), o, &det);
        }

        Fail(s, det);
        return (o[0], o[1]);
    }

    /// <summary>Covariance of the cubic spline values at xq1 and xq2.</summary>
    public static double CovarianceBetweenCubic(ReadOnlySpan<double> x, ReadOnlySpan<double> uY, End end, double xq1, double xq2)
    {
        double o = 0;
        double[] w = W(5 * x.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_covariance_between_cubic(px, (nuint)x.Length, pu, (nuint)uY.Length, NE(end), xq1, xq2, pw, (nuint)(5 * x.Length), &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>PCHIP value with uncertainty; RuleSwitch is true when the slope rule switches.</summary>
    public static (double Value, double Uncertainty, bool RuleSwitch) PchipU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, double xq)
    {
        double* o = stackalloc double[2];
        double[] w = W(3 * x.Length);
        int flag = 0;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_pchip_u(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, pw, (nuint)(3 * x.Length), o, &flag, &det);
        }

        Fail(s, det);
        return (o[0], o[1], flag != 0);
    }

    /// <summary>PCHIP value with uncertainty of the table and of xq.</summary>
    public static (double Value, double Uncertainty, bool RuleSwitch) PchipUXq(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, double xq, double uXq)
    {
        double* o = stackalloc double[2];
        double[] w = W(3 * x.Length);
        int flag = 0;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_pchip_u_xq(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, uXq, pw, (nuint)(3 * x.Length), o, &flag, &det);
        }

        Fail(s, det);
        return (o[0], o[1], flag != 0);
    }

    /// <summary>Akima value with uncertainty; RuleSwitch is true when the slope rule switches.</summary>
    public static (double Value, double Uncertainty, bool RuleSwitch) AkimaU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, double xq)
    {
        double* o = stackalloc double[2];
        double[] w = W(3 * x.Length);
        int flag = 0;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_akima_u(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, pw, (nuint)(3 * x.Length), o, &flag, &det);
        }

        Fail(s, det);
        return (o[0], o[1], flag != 0);
    }

    /// <summary>Akima value with uncertainty of the table and of xq.</summary>
    public static (double Value, double Uncertainty, bool RuleSwitch) AkimaUXq(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, double xq, double uXq)
    {
        double* o = stackalloc double[2];
        double[] w = W(3 * x.Length);
        int flag = 0;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pu = P(uY), pw = w)
        {
            s = Native.rm_interp_akima_u_xq(px, (nuint)x.Length, py, (nuint)y.Length, pu, (nuint)uY.Length, xq, uXq, pw, (nuint)(3 * x.Length), o, &flag, &det);
        }

        Fail(s, det);
        return (o[0], o[1], flag != 0);
    }
}
