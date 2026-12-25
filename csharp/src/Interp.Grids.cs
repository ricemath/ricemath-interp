namespace RiceMath.Interp;

public static unsafe partial class Interp
{
    private static (double[] Flat, nuint[] Lengths) Flat(double[][] axes)
    {
        double[] all = axes.SelectMany(a => a).ToArray();
        nuint[] lens = axes.Select(a => (nuint)a.Length).ToArray();
        return (all.Length == 0 ? new double[1] : all, lens.Length == 0 ? new nuint[1] : lens);
    }

    private static (float[] Flat, nuint[] Lengths) Flat(float[][] axes)
    {
        float[] all = axes.SelectMany(a => a).ToArray();
        nuint[] lens = axes.Select(a => (nuint)a.Length).ToArray();
        return (all.Length == 0 ? new float[1] : all, lens.Length == 0 ? new nuint[1] : lens);
    }

    /// <summary>The multilinear value at p. Each axis is strictly increasing; z is row-major, last axis fastest.</summary>
    public static double LinearNd(double[][] axes, ReadOnlySpan<double> z, ReadOnlySpan<double> p, Outside outside = Outside.Error)
    {
        double v;
        ErrorDetail det;
        ((double[] flat, nuint[] lens)) = Flat(axes);
        int s;
        fixed (double* pa = flat, pz = P(z), pp = P(p))
        fixed (nuint* pl = lens)
        {
            s = Native.rm_interp_linear_nd(pa, pl, (nuint)lens.Length, pz, (nuint)z.Length, pp, (nuint)p.Length, (int)outside, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The multilinear value at p and its partial derivatives, one for each axis.</summary>
    public static (double Value, double[] Gradient) LinearNdGrad(double[][] axes, ReadOnlySpan<double> z, ReadOnlySpan<double> p, Outside outside = Outside.Error)
    {
        double v;
        ErrorDetail det;
        (double[] flat, nuint[] lens) = Flat(axes);
        double[] g = new double[Math.Max(axes.Length, 1)];
        int s;
        fixed (double* pa = flat, pz = P(z), pp = P(p), pg = g)
        fixed (nuint* pl = lens)
        {
            s = Native.rm_interp_linear_nd_grad(pa, pl, (nuint)lens.Length, pz, (nuint)z.Length, pp, (nuint)p.Length, (int)outside, &v, pg, (nuint)axes.Length, &det);
        }

        Fail(s, det);
        return (v, g[..axes.Length]);
    }

    /// <summary>The value of the nearest grid knot at p.</summary>
    public static double NearestNd(double[][] axes, ReadOnlySpan<double> z, ReadOnlySpan<double> p, Outside outside = Outside.Error)
    {
        double v;
        ErrorDetail det;
        (double[] flat, nuint[] lens) = Flat(axes);
        int s;
        fixed (double* pa = flat, pz = P(z), pp = P(p))
        fixed (nuint* pl = lens)
        {
            s = Native.rm_interp_nearest_nd(pa, pl, (nuint)lens.Length, pz, (nuint)z.Length, pp, (nuint)p.Length, (int)outside, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The trilinear value and partials at p: value, d/dx, d/dy, d/dw. z[(i * ny + j) * nw + k].</summary>
    public static double[] Linear3(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> w, ReadOnlySpan<double> z, ReadOnlySpan<double> p, Outside outside = Outside.Error)
    {
        double[] o = new double[4];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = P(w), pz = P(z), pp = P(p), po = o)
        {
            s = Native.rm_interp_linear3(px, (nuint)x.Length, py, (nuint)y.Length, pw, (nuint)w.Length, pz, (nuint)z.Length, pp, (int)outside, po, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>The 7 blocks of slopes for the tricubic method (7 nx ny nw values).</summary>
    public static double[] TricubicSlopes(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> w, ReadOnlySpan<double> z)
    {
        nuint n = Native.rm_interp_tricubic_slopes_len((nuint)x.Length, (nuint)y.Length, (nuint)w.Length);
        if (n > int.MaxValue)
        {
            throw new ArgumentOutOfRangeException(nameof(x), "the grid is too large");
        }

        double[] slopes = new double[Math.Max((int)n, 1)];
        double[] work = new double[3 * Math.Max(Math.Max(x.Length, y.Length), Math.Max(w.Length, 1))];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = P(w), pz = P(z), pk = work, ps = slopes)
        {
            s = Native.rm_interp_tricubic_slopes(px, (nuint)x.Length, py, (nuint)y.Length, pw, (nuint)w.Length, pz, (nuint)z.Length, pk, (nuint)work.Length, ps, n, &det);
        }

        Fail(s, det);
        return slopes[..(int)n];
    }

    /// <summary>The tricubic value and partials at p: value, d/dx, d/dy, d/dw. slopes come from TricubicSlopes.</summary>
    public static double[] Tricubic(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> w, ReadOnlySpan<double> z, ReadOnlySpan<double> slopes, ReadOnlySpan<double> p, Outside outside = Outside.Error)
    {
        double[] o = new double[4];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = P(w), pz = P(z), ps = P(slopes), pp = P(p), po = o)
        {
            s = Native.rm_interp_tricubic(px, (nuint)x.Length, py, (nuint)y.Length, pw, (nuint)w.Length, pz, (nuint)z.Length, ps, (nuint)slopes.Length, pp, (int)outside, po, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Fit a radial basis function surface. pts holds the points one after the other (n * dim values). Returns the weights and tail, and the condition estimate.</summary>
    public static (double[] Coefficients, double Condition) RbfFit(RbfKernel kernel, int dim, ReadOnlySpan<double> pts, ReadOnlySpan<double> y, double shape, double smoothing)
    {
        nuint n = (nuint)y.Length;
        nuint nc = Native.rm_interp_rbf_coef_len((int)kernel, (nuint)dim, n);
        nuint nw = Native.rm_interp_rbf_work_len((int)kernel, (nuint)dim, n);
        if (nc > int.MaxValue || nw > int.MaxValue)
        {
            throw new ArgumentOutOfRangeException(nameof(y), "the kernel or the number of points is not valid");
        }

        double[] coef = new double[Math.Max((int)nc, 1)];
        double[] work = new double[Math.Max((int)nw, 1)];
        double cond;
        ErrorDetail det;
        int s;
        fixed (double* pp = P(pts), py = P(y), pk = work, pc = coef)
        {
            s = Native.rm_interp_rbf_fit((int)kernel, (nuint)dim, pp, py, n, shape, smoothing, pk, nw, pc, nc, &cond, &det);
        }

        Fail(s, det);
        return (coef[..(int)nc], cond);
    }

    /// <summary>The value of a fitted radial basis function surface at p (dim values).</summary>
    public static double RbfValue(RbfKernel kernel, int dim, ReadOnlySpan<double> pts, ReadOnlySpan<double> coef, double shape, ReadOnlySpan<double> p)
    {
        double v;
        ErrorDetail det;
        int s;
        nuint n = dim > 0 ? (nuint)(pts.Length / dim) : 0;
        fixed (double* pp = P(pts), pc = P(coef), pq = P(p))
        {
            s = Native.rm_interp_rbf_value((int)kernel, (nuint)dim, pp, n, pc, (nuint)coef.Length, shape, pq, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The inverse-distance-weighted value at p. power is 1 or more.</summary>
    public static double IdwValue(int dim, ReadOnlySpan<double> pts, ReadOnlySpan<double> y, uint power, ReadOnlySpan<double> p)
    {
        double v;
        ErrorDetail det;
        int s;
        fixed (double* pp = P(pts), py = P(y), pq = P(p))
        {
            s = Native.rm_interp_idw_value((nuint)dim, pp, py, (nuint)y.Length, power, pq, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The multilinear value at p. Each axis is strictly increasing; z is row-major, last axis fastest.</summary>
    public static float LinearNd(float[][] axes, ReadOnlySpan<float> z, ReadOnlySpan<float> p, Outside outside = Outside.Error)
    {
        float v;
        ErrorDetail det;
        ((float[] flat, nuint[] lens)) = Flat(axes);
        int s;
        fixed (float* pa = flat, pz = P(z), pp = P(p))
        fixed (nuint* pl = lens)
        {
            s = Native.rm_interp_linear_nd_f32(pa, pl, (nuint)lens.Length, pz, (nuint)z.Length, pp, (nuint)p.Length, (int)outside, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The multilinear value at p and its partial derivatives, one for each axis.</summary>
    public static (float Value, float[] Gradient) LinearNdGrad(float[][] axes, ReadOnlySpan<float> z, ReadOnlySpan<float> p, Outside outside = Outside.Error)
    {
        float v;
        ErrorDetail det;
        (float[] flat, nuint[] lens) = Flat(axes);
        float[] g = new float[Math.Max(axes.Length, 1)];
        int s;
        fixed (float* pa = flat, pz = P(z), pp = P(p), pg = g)
        fixed (nuint* pl = lens)
        {
            s = Native.rm_interp_linear_nd_grad_f32(pa, pl, (nuint)lens.Length, pz, (nuint)z.Length, pp, (nuint)p.Length, (int)outside, &v, pg, (nuint)axes.Length, &det);
        }

        Fail(s, det);
        return (v, g[..axes.Length]);
    }

    /// <summary>The value of the nearest grid knot at p.</summary>
    public static float NearestNd(float[][] axes, ReadOnlySpan<float> z, ReadOnlySpan<float> p, Outside outside = Outside.Error)
    {
        float v;
        ErrorDetail det;
        (float[] flat, nuint[] lens) = Flat(axes);
        int s;
        fixed (float* pa = flat, pz = P(z), pp = P(p))
        fixed (nuint* pl = lens)
        {
            s = Native.rm_interp_nearest_nd_f32(pa, pl, (nuint)lens.Length, pz, (nuint)z.Length, pp, (nuint)p.Length, (int)outside, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The trilinear value and partials at p: value, d/dx, d/dy, d/dw. z[(i * ny + j) * nw + k].</summary>
    public static float[] Linear3(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> w, ReadOnlySpan<float> z, ReadOnlySpan<float> p, Outside outside = Outside.Error)
    {
        float[] o = new float[4];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = P(w), pz = P(z), pp = P(p), po = o)
        {
            s = Native.rm_interp_linear3_f32(px, (nuint)x.Length, py, (nuint)y.Length, pw, (nuint)w.Length, pz, (nuint)z.Length, pp, (int)outside, po, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>The 7 blocks of slopes for the tricubic method (7 nx ny nw values).</summary>
    public static float[] TricubicSlopes(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> w, ReadOnlySpan<float> z)
    {
        nuint n = Native.rm_interp_tricubic_slopes_len((nuint)x.Length, (nuint)y.Length, (nuint)w.Length);
        if (n > int.MaxValue)
        {
            throw new ArgumentOutOfRangeException(nameof(x), "the grid is too large");
        }

        float[] slopes = new float[Math.Max((int)n, 1)];
        float[] work = new float[3 * Math.Max(Math.Max(x.Length, y.Length), Math.Max(w.Length, 1))];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = P(w), pz = P(z), pk = work, ps = slopes)
        {
            s = Native.rm_interp_tricubic_slopes_f32(px, (nuint)x.Length, py, (nuint)y.Length, pw, (nuint)w.Length, pz, (nuint)z.Length, pk, (nuint)work.Length, ps, n, &det);
        }

        Fail(s, det);
        return slopes[..(int)n];
    }

    /// <summary>The tricubic value and partials at p: value, d/dx, d/dy, d/dw. slopes come from TricubicSlopes.</summary>
    public static float[] Tricubic(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> w, ReadOnlySpan<float> z, ReadOnlySpan<float> slopes, ReadOnlySpan<float> p, Outside outside = Outside.Error)
    {
        float[] o = new float[4];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = P(w), pz = P(z), ps = P(slopes), pp = P(p), po = o)
        {
            s = Native.rm_interp_tricubic_f32(px, (nuint)x.Length, py, (nuint)y.Length, pw, (nuint)w.Length, pz, (nuint)z.Length, ps, (nuint)slopes.Length, pp, (int)outside, po, &det);
        }

        Fail(s, det);
        return o;
    }

    /// <summary>Fit a radial basis function surface. pts holds the points one after the other (n * dim values). Returns the weights and tail, and the condition estimate.</summary>
    public static (float[] Coefficients, float Condition) RbfFit(RbfKernel kernel, int dim, ReadOnlySpan<float> pts, ReadOnlySpan<float> y, float shape, float smoothing)
    {
        nuint n = (nuint)y.Length;
        nuint nc = Native.rm_interp_rbf_coef_len((int)kernel, (nuint)dim, n);
        nuint nw = Native.rm_interp_rbf_work_len((int)kernel, (nuint)dim, n);
        if (nc > int.MaxValue || nw > int.MaxValue)
        {
            throw new ArgumentOutOfRangeException(nameof(y), "the kernel or the number of points is not valid");
        }

        float[] coef = new float[Math.Max((int)nc, 1)];
        float[] work = new float[Math.Max((int)nw, 1)];
        float cond;
        ErrorDetail det;
        int s;
        fixed (float* pp = P(pts), py = P(y), pk = work, pc = coef)
        {
            s = Native.rm_interp_rbf_fit_f32((int)kernel, (nuint)dim, pp, py, n, shape, smoothing, pk, nw, pc, nc, &cond, &det);
        }

        Fail(s, det);
        return (coef[..(int)nc], cond);
    }

    /// <summary>The value of a fitted radial basis function surface at p (dim values).</summary>
    public static float RbfValue(RbfKernel kernel, int dim, ReadOnlySpan<float> pts, ReadOnlySpan<float> coef, float shape, ReadOnlySpan<float> p)
    {
        float v;
        ErrorDetail det;
        int s;
        nuint n = dim > 0 ? (nuint)(pts.Length / dim) : 0;
        fixed (float* pp = P(pts), pc = P(coef), pq = P(p))
        {
            s = Native.rm_interp_rbf_value_f32((int)kernel, (nuint)dim, pp, n, pc, (nuint)coef.Length, shape, pq, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The inverse-distance-weighted value at p. power is 1 or more.</summary>
    public static float IdwValue(int dim, ReadOnlySpan<float> pts, ReadOnlySpan<float> y, uint power, ReadOnlySpan<float> p)
    {
        float v;
        ErrorDetail det;
        int s;
        fixed (float* pp = P(pts), py = P(y), pq = P(p))
        {
            s = Native.rm_interp_idw_value_f32((nuint)dim, pp, py, (nuint)y.Length, power, pq, &v, &det);
        }

        Fail(s, det);
        return v;
    }
}
