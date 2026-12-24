namespace RiceMath.Interp;

public static unsafe partial class Interp
{
    /// <summary>The B-spline basis functions of degree k that are not 0 at x, and the span index.</summary>
    public static (double[] Values, int Span) BsplineBasis(ReadOnlySpan<double> t, int k, double x)
    {
        double[] o = Out(k + 1);
        nuint span;
        ErrorDetail det;
        int s;
        fixed (double* pt = P(t), po = o)
        {
            s = Native.rm_interp_bspline_basis(pt, (nuint)t.Length, (nuint)k, x, po, (nuint)(k + 1), &span, &det);
        }

        Fail(s, det);
        return (o[..(k + 1)], (int)span);
    }

    /// <summary>The basis functions and their derivatives of orders 0 to order: row r holds the derivative of order r.</summary>
    public static (double[] Values, int Span) BsplineBasisDerivs(ReadOnlySpan<double> t, int k, double x, int order)
    {
        int len = (order + 1) * (k + 1);
        double[] o = Out(len);
        nuint span;
        ErrorDetail det;
        int s;
        fixed (double* pt = P(t), po = o)
        {
            s = Native.rm_interp_bspline_basis_derivs(pt, (nuint)t.Length, (nuint)k, x, (nuint)order, po, (nuint)len, &span, &det);
        }

        Fail(s, det);
        return (o[..len], (int)span);
    }

    /// <summary>The value of a B-spline at x.</summary>
    public static double BsplineValue(ReadOnlySpan<double> t, ReadOnlySpan<double> c, int k, double x)
    {
        double v;
        ErrorDetail det;
        int s;
        fixed (double* pt = P(t), pc = P(c))
        {
            s = Native.rm_interp_bspline_value(pt, (nuint)t.Length, pc, (nuint)c.Length, (nuint)k, x, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The derivative of the given order of a B-spline at x.</summary>
    public static double BsplineDerivative(ReadOnlySpan<double> t, ReadOnlySpan<double> c, int k, double x, int order, Extrapolate extrapolate)
    {
        double v;
        ErrorDetail det;
        int s;
        fixed (double* pt = P(t), pc = P(c))
        {
            s = Native.rm_interp_bspline_derivative(pt, (nuint)t.Length, pc, (nuint)c.Length, (nuint)k, x, (nuint)order, (int)extrapolate, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The integral of a B-spline from a to b.</summary>
    public static double BsplineIntegral(ReadOnlySpan<double> t, ReadOnlySpan<double> c, int k, double a, double b)
    {
        double v;
        ErrorDetail det;
        int s;
        fixed (double* pt = P(t), pc = P(c))
        {
            s = Native.rm_interp_bspline_integral(pt, (nuint)t.Length, pc, (nuint)c.Length, (nuint)k, a, b, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>Insert the knot x without a change of the curve; returns the new knots and coefficients.</summary>
    public static (double[] T, double[] C) BsplineInsertKnot(ReadOnlySpan<double> t, ReadOnlySpan<double> c, int k, double x)
    {
        double[] to = Out(t.Length + 1);
        double[] co = Out(c.Length + 1);
        ErrorDetail det;
        int s;
        fixed (double* pt = P(t), pc = P(c), pto = to, pco = co)
        {
            s = Native.rm_interp_bspline_insert_knot(pt, (nuint)t.Length, pc, (nuint)c.Length, (nuint)k, x, pto, (nuint)(t.Length + 1), pco, (nuint)(c.Length + 1), &det);
        }

        Fail(s, det);
        return (to[..(t.Length + 1)], co[..(c.Length + 1)]);
    }

    /// <summary>The coefficients of the B-spline with the given knots that passes through the points.</summary>
    public static double[] BsplineInterpolateKnots(ReadOnlySpan<double> t, ReadOnlySpan<double> x, ReadOnlySpan<double> y, int k)
    {
        SameLength(x.Length, y.Length, "y");
        int nc = Math.Max(t.Length - k - 1, 0);
        double[] c = Out(nc);
        double[] work = Out(nc * (3 * k + 2));
        ErrorDetail det;
        int s;
        fixed (double* pt = P(t), px = P(x), py = P(y), pc = c, pw = work)
        {
            s = Native.rm_interp_bspline_interpolate_knots(pt, (nuint)t.Length, px, py, (nuint)x.Length, (nuint)k, pc, (nuint)nc, pw, (nuint)work.Length, &det);
        }

        Fail(s, det);
        return c[..nc];
    }

    /// <summary>Interpolate the points with a B-spline of degree k and not-a-knot ends; returns the knots and coefficients.</summary>
    public static (double[] T, double[] C) BsplineInterpolate(ReadOnlySpan<double> x, ReadOnlySpan<double> y, int k)
    {
        return BsplineInterpolateEnd(x, y, k, BsplineEnd.NotAKnot, default, default);
    }

    /// <summary>Interpolate the points with an end condition; left and right hold (k-1)/2 end derivatives for Clamped.</summary>
    public static (double[] T, double[] C) BsplineInterpolateEnd(ReadOnlySpan<double> x, ReadOnlySpan<double> y, int k, BsplineEnd end, ReadOnlySpan<double> left, ReadOnlySpan<double> right)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        int nt = end == BsplineEnd.NotAKnot ? n + k + 1 : n + 2 * k;
        int nc = end == BsplineEnd.NotAKnot ? n : n + k - 1;
        double[] t = Out(nt);
        double[] c = Out(nc);
        double[] work = Out(nc * (3 * k + 2));
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pl = left, pr = right, pt = t, pc = c, pw = work)
        {
            s = Native.rm_interp_bspline_interpolate_end(px, py, (nuint)n, (nuint)k, (int)end, pl, pr, (nuint)left.Length, pt, (nuint)nt, pc, (nuint)nc, pw, (nuint)work.Length, &det);
        }

        Fail(s, det);
        return (t[..nt], c[..nc]);
    }

    /// <summary>The least-squares B-spline with the given knots for the points.</summary>
    public static double[] BsplineLeastSquares(ReadOnlySpan<double> t, ReadOnlySpan<double> x, ReadOnlySpan<double> y, int k)
    {
        SameLength(x.Length, y.Length, "y");
        int nc = Math.Max(t.Length - k - 1, 0);
        double[] c = Out(nc);
        double[] work = Out(nc * (3 * k + 2));
        ErrorDetail det;
        int s;
        fixed (double* pt = P(t), px = P(x), py = P(y), pc = c, pw = work)
        {
            s = Native.rm_interp_bspline_least_squares(pt, (nuint)t.Length, px, py, (nuint)x.Length, (nuint)k, pc, (nuint)nc, pw, (nuint)work.Length, &det);
        }

        Fail(s, det);
        return c[..nc];
    }

    /// <summary>A natural cubic smoothing spline with the smoothing parameter lambda (0 or more). w is null for unit weights.</summary>
    public static SmoothingFit SmoothingSplineLambda(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double[]? w, double lambda)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        double[] fit = Out(n);
        double[] slopes = Out(n);
        double[] work = Out(7 * n);
        double[] info = new double[3];
        double[] wv = w ?? new double[1];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = wv, pf = fit, ps = slopes, pk = work, pi = info)
        {
            s = Native.rm_interp_smoothing_spline_lambda(px, py, w is null ? null : pw, (nuint)n, lambda, pf, ps, pk, (nuint)work.Length, pi, &det);
        }

        Fail(s, det);
        return new SmoothingFit(fit[..n], slopes[..n], info[0], info[1], info[2]);
    }

    /// <summary>A natural cubic smoothing spline whose weighted squared error is target. w is null for unit weights.</summary>
    public static SmoothingFit SmoothingSplineSse(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double[]? w, double target)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        double[] fit = Out(n);
        double[] slopes = Out(n);
        double[] work = Out(7 * n);
        double[] info = new double[3];
        double[] wv = w ?? new double[1];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = wv, pf = fit, ps = slopes, pk = work, pi = info)
        {
            s = Native.rm_interp_smoothing_spline_sse(px, py, w is null ? null : pw, (nuint)n, target, pf, ps, pk, (nuint)work.Length, pi, &det);
        }

        Fail(s, det);
        return new SmoothingFit(fit[..n], slopes[..n], info[0], info[1], info[2]);
    }

    /// <summary>A natural cubic smoothing spline with lambda chosen by generalized cross-validation. w is null for unit weights.</summary>
    public static SmoothingFit SmoothingSplineGcv(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double[]? w)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        double[] fit = Out(n);
        double[] slopes = Out(n);
        double[] work = Out(7 * n);
        double[] info = new double[3];
        double[] wv = w ?? new double[1];
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = wv, pf = fit, ps = slopes, pk = work, pi = info)
        {
            s = Native.rm_interp_smoothing_spline_gcv(px, py, w is null ? null : pw, (nuint)n, 0, pf, ps, pk, (nuint)work.Length, pi, &det);
        }

        Fail(s, det);
        return new SmoothingFit(fit[..n], slopes[..n], info[0], info[1], info[2]);
    }

    /// <summary>The B-spline basis functions of degree k that are not 0 at x, and the span index.</summary>
    public static (float[] Values, int Span) BsplineBasis(ReadOnlySpan<float> t, int k, float x)
    {
        float[] o = OutF32(k + 1);
        nuint span;
        ErrorDetail det;
        int s;
        fixed (float* pt = P(t), po = o)
        {
            s = Native.rm_interp_bspline_basis_f32(pt, (nuint)t.Length, (nuint)k, x, po, (nuint)(k + 1), &span, &det);
        }

        Fail(s, det);
        return (o[..(k + 1)], (int)span);
    }

    /// <summary>The basis functions and their derivatives of orders 0 to order: row r holds the derivative of order r.</summary>
    public static (float[] Values, int Span) BsplineBasisDerivs(ReadOnlySpan<float> t, int k, float x, int order)
    {
        int len = (order + 1) * (k + 1);
        float[] o = OutF32(len);
        nuint span;
        ErrorDetail det;
        int s;
        fixed (float* pt = P(t), po = o)
        {
            s = Native.rm_interp_bspline_basis_derivs_f32(pt, (nuint)t.Length, (nuint)k, x, (nuint)order, po, (nuint)len, &span, &det);
        }

        Fail(s, det);
        return (o[..len], (int)span);
    }

    /// <summary>The value of a B-spline at x.</summary>
    public static float BsplineValue(ReadOnlySpan<float> t, ReadOnlySpan<float> c, int k, float x)
    {
        float v;
        ErrorDetail det;
        int s;
        fixed (float* pt = P(t), pc = P(c))
        {
            s = Native.rm_interp_bspline_value_f32(pt, (nuint)t.Length, pc, (nuint)c.Length, (nuint)k, x, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The derivative of the given order of a B-spline at x.</summary>
    public static float BsplineDerivative(ReadOnlySpan<float> t, ReadOnlySpan<float> c, int k, float x, int order, Extrapolate extrapolate)
    {
        float v;
        ErrorDetail det;
        int s;
        fixed (float* pt = P(t), pc = P(c))
        {
            s = Native.rm_interp_bspline_derivative_f32(pt, (nuint)t.Length, pc, (nuint)c.Length, (nuint)k, x, (nuint)order, (int)extrapolate, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The integral of a B-spline from a to b.</summary>
    public static float BsplineIntegral(ReadOnlySpan<float> t, ReadOnlySpan<float> c, int k, float a, float b)
    {
        float v;
        ErrorDetail det;
        int s;
        fixed (float* pt = P(t), pc = P(c))
        {
            s = Native.rm_interp_bspline_integral_f32(pt, (nuint)t.Length, pc, (nuint)c.Length, (nuint)k, a, b, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>Insert the knot x without a change of the curve; returns the new knots and coefficients.</summary>
    public static (float[] T, float[] C) BsplineInsertKnot(ReadOnlySpan<float> t, ReadOnlySpan<float> c, int k, float x)
    {
        float[] to = OutF32(t.Length + 1);
        float[] co = OutF32(c.Length + 1);
        ErrorDetail det;
        int s;
        fixed (float* pt = P(t), pc = P(c), pto = to, pco = co)
        {
            s = Native.rm_interp_bspline_insert_knot_f32(pt, (nuint)t.Length, pc, (nuint)c.Length, (nuint)k, x, pto, (nuint)(t.Length + 1), pco, (nuint)(c.Length + 1), &det);
        }

        Fail(s, det);
        return (to[..(t.Length + 1)], co[..(c.Length + 1)]);
    }

    /// <summary>The coefficients of the B-spline with the given knots that passes through the points.</summary>
    public static float[] BsplineInterpolateKnots(ReadOnlySpan<float> t, ReadOnlySpan<float> x, ReadOnlySpan<float> y, int k)
    {
        SameLength(x.Length, y.Length, "y");
        int nc = Math.Max(t.Length - k - 1, 0);
        float[] c = OutF32(nc);
        float[] work = OutF32(nc * (3 * k + 2));
        ErrorDetail det;
        int s;
        fixed (float* pt = P(t), px = P(x), py = P(y), pc = c, pw = work)
        {
            s = Native.rm_interp_bspline_interpolate_knots_f32(pt, (nuint)t.Length, px, py, (nuint)x.Length, (nuint)k, pc, (nuint)nc, pw, (nuint)work.Length, &det);
        }

        Fail(s, det);
        return c[..nc];
    }

    /// <summary>Interpolate the points with a B-spline of degree k and not-a-knot ends; returns the knots and coefficients.</summary>
    public static (float[] T, float[] C) BsplineInterpolate(ReadOnlySpan<float> x, ReadOnlySpan<float> y, int k)
    {
        return BsplineInterpolateEnd(x, y, k, BsplineEnd.NotAKnot, default, default);
    }

    /// <summary>Interpolate the points with an end condition; left and right hold (k-1)/2 end derivatives for Clamped.</summary>
    public static (float[] T, float[] C) BsplineInterpolateEnd(ReadOnlySpan<float> x, ReadOnlySpan<float> y, int k, BsplineEnd end, ReadOnlySpan<float> left, ReadOnlySpan<float> right)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        int nt = end == BsplineEnd.NotAKnot ? n + k + 1 : n + 2 * k;
        int nc = end == BsplineEnd.NotAKnot ? n : n + k - 1;
        float[] t = OutF32(nt);
        float[] c = OutF32(nc);
        float[] work = OutF32(nc * (3 * k + 2));
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pl = left, pr = right, pt = t, pc = c, pw = work)
        {
            s = Native.rm_interp_bspline_interpolate_end_f32(px, py, (nuint)n, (nuint)k, (int)end, pl, pr, (nuint)left.Length, pt, (nuint)nt, pc, (nuint)nc, pw, (nuint)work.Length, &det);
        }

        Fail(s, det);
        return (t[..nt], c[..nc]);
    }

    /// <summary>The least-squares B-spline with the given knots for the points.</summary>
    public static float[] BsplineLeastSquares(ReadOnlySpan<float> t, ReadOnlySpan<float> x, ReadOnlySpan<float> y, int k)
    {
        SameLength(x.Length, y.Length, "y");
        int nc = Math.Max(t.Length - k - 1, 0);
        float[] c = OutF32(nc);
        float[] work = OutF32(nc * (3 * k + 2));
        ErrorDetail det;
        int s;
        fixed (float* pt = P(t), px = P(x), py = P(y), pc = c, pw = work)
        {
            s = Native.rm_interp_bspline_least_squares_f32(pt, (nuint)t.Length, px, py, (nuint)x.Length, (nuint)k, pc, (nuint)nc, pw, (nuint)work.Length, &det);
        }

        Fail(s, det);
        return c[..nc];
    }

    /// <summary>A natural cubic smoothing spline with the smoothing parameter lambda (0 or more). w is null for unit weights.</summary>
    public static SmoothingFitF32 SmoothingSplineLambda(ReadOnlySpan<float> x, ReadOnlySpan<float> y, float[]? w, float lambda)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        float[] fit = OutF32(n);
        float[] slopes = OutF32(n);
        float[] work = OutF32(7 * n);
        float[] info = new float[3];
        float[] wv = w ?? new float[1];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = wv, pf = fit, ps = slopes, pk = work, pi = info)
        {
            s = Native.rm_interp_smoothing_spline_lambda_f32(px, py, w is null ? null : pw, (nuint)n, lambda, pf, ps, pk, (nuint)work.Length, pi, &det);
        }

        Fail(s, det);
        return new SmoothingFitF32(fit[..n], slopes[..n], info[0], info[1], info[2]);
    }

    /// <summary>A natural cubic smoothing spline whose weighted squared error is target. w is null for unit weights.</summary>
    public static SmoothingFitF32 SmoothingSplineSse(ReadOnlySpan<float> x, ReadOnlySpan<float> y, float[]? w, float target)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        float[] fit = OutF32(n);
        float[] slopes = OutF32(n);
        float[] work = OutF32(7 * n);
        float[] info = new float[3];
        float[] wv = w ?? new float[1];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = wv, pf = fit, ps = slopes, pk = work, pi = info)
        {
            s = Native.rm_interp_smoothing_spline_sse_f32(px, py, w is null ? null : pw, (nuint)n, target, pf, ps, pk, (nuint)work.Length, pi, &det);
        }

        Fail(s, det);
        return new SmoothingFitF32(fit[..n], slopes[..n], info[0], info[1], info[2]);
    }

    /// <summary>A natural cubic smoothing spline with lambda chosen by generalized cross-validation. w is null for unit weights.</summary>
    public static SmoothingFitF32 SmoothingSplineGcv(ReadOnlySpan<float> x, ReadOnlySpan<float> y, float[]? w)
    {
        SameLength(x.Length, y.Length, "y");
        int n = x.Length;
        float[] fit = OutF32(n);
        float[] slopes = OutF32(n);
        float[] work = OutF32(7 * n);
        float[] info = new float[3];
        float[] wv = w ?? new float[1];
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = wv, pf = fit, ps = slopes, pk = work, pi = info)
        {
            s = Native.rm_interp_smoothing_spline_gcv_f32(px, py, w is null ? null : pw, (nuint)n, 0, pf, ps, pk, (nuint)work.Length, pi, &det);
        }

        Fail(s, det);
        return new SmoothingFitF32(fit[..n], slopes[..n], info[0], info[1], info[2]);
    }
}
