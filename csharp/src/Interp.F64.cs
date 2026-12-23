namespace RiceMath.Interp;

public static unsafe partial class Interp
{
    private static ReadOnlySpan<double> P(ReadOnlySpan<double> s) => s.IsEmpty ? new double[1] : s;

    private static double[] Out(int n) => new double[Math.Max(n, 1)];

    /// <summary>Slopes of a cubic spline with the given end condition.</summary>
    public static double[] CubicSplineSlopes(ReadOnlySpan<double> x, ReadOnlySpan<double> y, End end)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        double[] d = Out(n);
        double[] work = Out(n);
        var e = new NativeEnd { Kind = (int)end.Kind, Left = (double)end.Left, Right = (double)end.Right };
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = work, pd = d)
        {
            s = Native.rm_interp_cubic_spline_slopes(px, py, (nuint)n, e, pw, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Slopes of a periodic cubic spline.</summary>
    public static double[] PeriodicSplineSlopes(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        double[] d = Out(n);
        double[] work = Out(2 * n);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = work, pd = d)
        {
            s = Native.rm_interp_periodic_spline_slopes(px, py, (nuint)n, pw, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Slopes of a monotone piecewise cubic (PCHIP).</summary>
    public static double[] PchipSlopes(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        double[] d = Out(n);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pd = d)
        {
            s = Native.rm_interp_pchip_slopes(px, py, (nuint)n, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Slopes of an Akima spline.</summary>
    public static double[] AkimaSlopes(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        double[] d = Out(n);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pd = d)
        {
            s = Native.rm_interp_akima_slopes(px, py, (nuint)n, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Slopes of a modified Akima spline.</summary>
    public static double[] MakimaSlopes(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        double[] d = Out(n);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pd = d)
        {
            s = Native.rm_interp_makima_slopes(px, py, (nuint)n, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Check that x is a grid of at least minPoints finite, strictly increasing values.</summary>
    public static void CheckGrid(ReadOnlySpan<double> x, int minPoints)
    {
        ErrorDetail det;
        int s;
        fixed (double* px = P(x))
        {
            s = Native.rm_interp_check_grid(px, (nuint)x.Length, (nuint)Math.Max(minPoints, 0), &det);
        }

        Fail(s, det);
    }

    /// <summary>Check that every value is finite.</summary>
    public static void CheckValues(ReadOnlySpan<double> v)
    {
        ErrorDetail det;
        int s;
        fixed (double* pv = P(v))
        {
            s = Native.rm_interp_check_values(pv, (nuint)v.Length, &det);
        }

        Fail(s, det);
    }

    /// <summary>Index of the interval of x that holds t.</summary>
    public static int FindInterval(ReadOnlySpan<double> x, double t)
    {
        ErrorDetail det;
        nuint o;
        int s;
        fixed (double* px = P(x))
        {
            s = Native.rm_interp_find_interval(px, (nuint)x.Length, t, &o, &det);
        }

        Fail(s, det);
        return (int)o;
    }

    /// <summary>Value and derivative of the broken line through the points.</summary>
    public static Eval2 LinearEval(ReadOnlySpan<double> x, ReadOnlySpan<double> y, Extrapolate extrapolate, double t)
    {
        SameLength(x.Length, y.Length, "y");
        double* o = stackalloc double[2];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y))
        {
            var c = new NativeCurve { X = px, Y = py, D = null, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_linear_eval(&c, t, o, &det);
        }

        Fail(s, det);
        return new Eval2(o[0], o[1]);
    }

    /// <summary>Integral of the broken line from a to b.</summary>
    public static double LinearIntegral(ReadOnlySpan<double> x, ReadOnlySpan<double> y, Extrapolate extrapolate, double a, double b)
    {
        SameLength(x.Length, y.Length, "y");
        double o;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y))
        {
            var c = new NativeCurve { X = px, Y = py, D = null, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_linear_integral(&c, a, b, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Value, first and second derivative of the piecewise cubic with the given slopes d.</summary>
    public static Eval3 CubicEval(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> d, Extrapolate extrapolate, double t)
    {
        SameLength(x.Length, y.Length, "y");
        SameLength(x.Length, d.Length, "d");
        double* o = stackalloc double[3];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pd = P(d))
        {
            var c = new NativeCurve { X = px, Y = py, D = pd, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_cubic_eval(&c, t, o, &det);
        }

        Fail(s, det);
        return new Eval3(o[0], o[1], o[2]);
    }

    /// <summary>Integral of the piecewise cubic from a to b.</summary>
    public static double CubicIntegral(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> d, Extrapolate extrapolate, double a, double b)
    {
        SameLength(x.Length, y.Length, "y");
        SameLength(x.Length, d.Length, "d");
        double o;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pd = P(d))
        {
            var c = new NativeCurve { X = px, Y = py, D = pd, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_cubic_integral(&c, a, b, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Values of the broken line at the sorted points t.</summary>
    public static double[] LinearValuesSorted(ReadOnlySpan<double> x, ReadOnlySpan<double> y, Extrapolate extrapolate, ReadOnlySpan<double> t)
    {
        SameLength(x.Length, y.Length, "y");
        double[] o = Out(t.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pt = P(t), po = o)
        {
            var c = new NativeCurve { X = px, Y = py, D = null, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_linear_values_sorted(&c, pt, (nuint)t.Length, po, &det);
        }

        Fail(s, det);
        return o.Length == t.Length ? o : new double[t.Length];
    }

    /// <summary>Values of the piecewise cubic with slopes d at the sorted points t.</summary>
    public static double[] CubicValuesSorted(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> d, Extrapolate extrapolate, ReadOnlySpan<double> t)
    {
        SameLength(x.Length, y.Length, "y");
        SameLength(x.Length, d.Length, "d");
        double[] o = Out(t.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pd = P(d), pt = P(t), po = o)
        {
            var c = new NativeCurve { X = px, Y = py, D = pd, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_cubic_values_sorted(&c, pt, (nuint)t.Length, po, &det);
        }

        Fail(s, det);
        return o.Length == t.Length ? o : new double[t.Length];
    }

    /// <summary>Bilinear value and slopes; z[i * y.Length + j] is the value at (x[i], y[j]).</summary>
    public static Surface Bilinear(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> z, double px, double py, Extrapolate extrapolate)
    {
        SameLength(x.Length * y.Length, z.Length, "z");
        double* o = stackalloc double[3];
        ErrorDetail det;
        int s;
        fixed (double* qx = P(x), qy = P(y), qz = P(z))
        {
            var g = new NativeGrid { X = qx, Nx = (nuint)x.Length, Y = qy, Ny = (nuint)y.Length, Z = qz };
            s = Native.rm_interp_bilinear(&g, px, py, (int)extrapolate, o, &det);
        }

        Fail(s, det);
        return new Surface(o[0], o[1], o[2]);
    }

    /// <summary>Slopes for a bicubic surface: 3 * x.Length * y.Length values (zx, zy, zxy blocks).</summary>
    public static double[] BicubicSlopes(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> z)
    {
        SameLength(x.Length * y.Length, z.Length, "z");
        double[] work = Out(3 * Math.Max(x.Length, y.Length));
        double[] slopes = Out(3 * x.Length * y.Length);
        ErrorDetail det;
        int s;
        fixed (double* qx = P(x), qy = P(y), qz = P(z), pw = work, ps = slopes)
        {
            var g = new NativeGrid { X = qx, Nx = (nuint)x.Length, Y = qy, Ny = (nuint)y.Length, Z = qz };
            s = Native.rm_interp_bicubic_slopes(&g, pw, ps, &det);
        }

        Fail(s, det);
        return slopes;
    }

    /// <summary>Bicubic value and slopes with the slopes from BicubicSlopes.</summary>
    public static Surface Bicubic(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> z, ReadOnlySpan<double> slopes, double px, double py, Extrapolate extrapolate)
    {
        SameLength(x.Length * y.Length, z.Length, "z");
        SameLength(3 * x.Length * y.Length, slopes.Length, "slopes");
        double* o = stackalloc double[3];
        ErrorDetail det;
        int s;
        fixed (double* qx = P(x), qy = P(y), qz = P(z), ps = P(slopes))
        {
            var g = new NativeGrid { X = qx, Nx = (nuint)x.Length, Y = qy, Ny = (nuint)y.Length, Z = qz };
            s = Native.rm_interp_bicubic(&g, ps, px, py, (int)extrapolate, o, &det);
        }

        Fail(s, det);
        return new Surface(o[0], o[1], o[2]);
    }
}
