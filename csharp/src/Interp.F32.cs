namespace RiceMath.Interp;

public static unsafe partial class Interp
{
    private static ReadOnlySpan<float> P(ReadOnlySpan<float> s) => s.IsEmpty ? new float[1] : s;

    private static float[] OutF32(int n) => new float[Math.Max(n, 1)];

    /// <summary>Slopes of a cubic spline with the given end condition.</summary>
    public static float[] CubicSplineSlopes(ReadOnlySpan<float> x, ReadOnlySpan<float> y, End end)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        float[] d = OutF32(n);
        float[] work = OutF32(n);
        var e = new NativeEndF32 { Kind = (int)end.Kind, Left = (float)end.Left, Right = (float)end.Right };
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = work, pd = d)
        {
            s = Native.rm_interp_cubic_spline_slopes_f32(px, py, (nuint)n, e, pw, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Slopes of a periodic cubic spline.</summary>
    public static float[] PeriodicSplineSlopes(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        float[] d = OutF32(n);
        float[] work = OutF32(2 * n);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = work, pd = d)
        {
            s = Native.rm_interp_periodic_spline_slopes_f32(px, py, (nuint)n, pw, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Slopes of a monotone piecewise cubic (PCHIP).</summary>
    public static float[] PchipSlopes(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        float[] d = OutF32(n);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pd = d)
        {
            s = Native.rm_interp_pchip_slopes_f32(px, py, (nuint)n, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Slopes of an Akima spline.</summary>
    public static float[] AkimaSlopes(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        float[] d = OutF32(n);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pd = d)
        {
            s = Native.rm_interp_akima_slopes_f32(px, py, (nuint)n, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Slopes of a modified Akima spline.</summary>
    public static float[] MakimaSlopes(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        float[] d = OutF32(n);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pd = d)
        {
            s = Native.rm_interp_makima_slopes_f32(px, py, (nuint)n, pd, &det);
        }

        Fail(s, det);
        return d;
    }

    /// <summary>Check that x is a grid of at least minPoints finite, strictly increasing values.</summary>
    public static void CheckGrid(ReadOnlySpan<float> x, int minPoints)
    {
        ErrorDetail det;
        int s;
        fixed (float* px = P(x))
        {
            s = Native.rm_interp_check_grid_f32(px, (nuint)x.Length, (nuint)Math.Max(minPoints, 0), &det);
        }

        Fail(s, det);
    }

    /// <summary>Check that every value is finite.</summary>
    public static void CheckValues(ReadOnlySpan<float> v)
    {
        ErrorDetail det;
        int s;
        fixed (float* pv = P(v))
        {
            s = Native.rm_interp_check_values_f32(pv, (nuint)v.Length, &det);
        }

        Fail(s, det);
    }

    /// <summary>Index of the interval of x that holds t.</summary>
    public static int FindInterval(ReadOnlySpan<float> x, float t)
    {
        ErrorDetail det;
        nuint o;
        int s;
        fixed (float* px = P(x))
        {
            s = Native.rm_interp_find_interval_f32(px, (nuint)x.Length, t, &o, &det);
        }

        Fail(s, det);
        return (int)o;
    }

    /// <summary>Value and derivative of the broken line through the points.</summary>
    public static Eval2 LinearEval(ReadOnlySpan<float> x, ReadOnlySpan<float> y, Extrapolate extrapolate, float t)
    {
        SameLength(x.Length, y.Length, "y");
        float* o = stackalloc float[2];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y))
        {
            var c = new NativeCurveF32 { X = px, Y = py, D = null, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_linear_eval_f32(&c, t, o, &det);
        }

        Fail(s, det);
        return new Eval2(o[0], o[1]);
    }

    /// <summary>Integral of the broken line from a to b.</summary>
    public static float LinearIntegral(ReadOnlySpan<float> x, ReadOnlySpan<float> y, Extrapolate extrapolate, float a, float b)
    {
        SameLength(x.Length, y.Length, "y");
        float o;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y))
        {
            var c = new NativeCurveF32 { X = px, Y = py, D = null, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_linear_integral_f32(&c, a, b, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Value, first and second derivative of the piecewise cubic with the given slopes d.</summary>
    public static Eval3 CubicEval(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> d, Extrapolate extrapolate, float t)
    {
        SameLength(x.Length, y.Length, "y");
        SameLength(x.Length, d.Length, "d");
        float* o = stackalloc float[3];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pd = P(d))
        {
            var c = new NativeCurveF32 { X = px, Y = py, D = pd, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_cubic_eval_f32(&c, t, o, &det);
        }

        Fail(s, det);
        return new Eval3(o[0], o[1], o[2]);
    }

    /// <summary>Integral of the piecewise cubic from a to b.</summary>
    public static float CubicIntegral(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> d, Extrapolate extrapolate, float a, float b)
    {
        SameLength(x.Length, y.Length, "y");
        SameLength(x.Length, d.Length, "d");
        float o;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pd = P(d))
        {
            var c = new NativeCurveF32 { X = px, Y = py, D = pd, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_cubic_integral_f32(&c, a, b, &o, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Values of the broken line at the sorted points t.</summary>
    public static float[] LinearValuesSorted(ReadOnlySpan<float> x, ReadOnlySpan<float> y, Extrapolate extrapolate, ReadOnlySpan<float> t)
    {
        SameLength(x.Length, y.Length, "y");
        float[] o = OutF32(t.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pt = P(t), po = o)
        {
            var c = new NativeCurveF32 { X = px, Y = py, D = null, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_linear_values_sorted_f32(&c, pt, (nuint)t.Length, po, &det);
        }

        Fail(s, det);
        return o.Length == t.Length ? o : new float[t.Length];
    }

    /// <summary>Values of the piecewise cubic with slopes d at the sorted points t.</summary>
    public static float[] CubicValuesSorted(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> d, Extrapolate extrapolate, ReadOnlySpan<float> t)
    {
        SameLength(x.Length, y.Length, "y");
        SameLength(x.Length, d.Length, "d");
        float[] o = OutF32(t.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pd = P(d), pt = P(t), po = o)
        {
            var c = new NativeCurveF32 { X = px, Y = py, D = pd, N = (nuint)x.Length, Extrapolate = (int)extrapolate };
            s = Native.rm_interp_cubic_values_sorted_f32(&c, pt, (nuint)t.Length, po, &det);
        }

        Fail(s, det);
        return o.Length == t.Length ? o : new float[t.Length];
    }

    /// <summary>Bilinear value and slopes; z[i * y.Length + j] is the value at (x[i], y[j]).</summary>
    public static Surface Bilinear(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> z, float px, float py, Extrapolate extrapolate)
    {
        SameLength(x.Length * y.Length, z.Length, "z");
        float* o = stackalloc float[3];
        ErrorDetail det;
        int s;
        fixed (float* qx = P(x), qy = P(y), qz = P(z))
        {
            var g = new NativeGridF32 { X = qx, Nx = (nuint)x.Length, Y = qy, Ny = (nuint)y.Length, Z = qz };
            s = Native.rm_interp_bilinear_f32(&g, px, py, (int)extrapolate, o, &det);
        }

        Fail(s, det);
        return new Surface(o[0], o[1], o[2]);
    }

    /// <summary>Slopes for a bicubic surface: 3 * x.Length * y.Length values (zx, zy, zxy blocks).</summary>
    public static float[] BicubicSlopes(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> z)
    {
        SameLength(x.Length * y.Length, z.Length, "z");
        float[] work = OutF32(3 * Math.Max(x.Length, y.Length));
        float[] slopes = OutF32(3 * x.Length * y.Length);
        ErrorDetail det;
        int s;
        fixed (float* qx = P(x), qy = P(y), qz = P(z), pw = work, ps = slopes)
        {
            var g = new NativeGridF32 { X = qx, Nx = (nuint)x.Length, Y = qy, Ny = (nuint)y.Length, Z = qz };
            s = Native.rm_interp_bicubic_slopes_f32(&g, pw, ps, &det);
        }

        Fail(s, det);
        return slopes;
    }

    /// <summary>Bicubic value and slopes with the slopes from BicubicSlopes.</summary>
    public static Surface Bicubic(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> z, ReadOnlySpan<float> slopes, float px, float py, Extrapolate extrapolate)
    {
        SameLength(x.Length * y.Length, z.Length, "z");
        SameLength(3 * x.Length * y.Length, slopes.Length, "slopes");
        float* o = stackalloc float[3];
        ErrorDetail det;
        int s;
        fixed (float* qx = P(x), qy = P(y), qz = P(z), ps = P(slopes))
        {
            var g = new NativeGridF32 { X = qx, Nx = (nuint)x.Length, Y = qy, Ny = (nuint)y.Length, Z = qz };
            s = Native.rm_interp_bicubic_f32(&g, ps, px, py, (int)extrapolate, o, &det);
        }

        Fail(s, det);
        return new Surface(o[0], o[1], o[2]);
    }
}
